import AppKit
import Foundation

// MARK: - Discovered ML Process

struct MLProcess {
    let pid: pid_t
    let name: String
    let detail: String
    let rssMB: Int
}

class SocraticMenuBar: NSObject, NSApplicationDelegate {
    private var statusItem: NSStatusItem!
    private var process: Process?
    private var outputPipe: Pipe?
    private var logWindow: NSWindow?
    private var logTextView: NSTextView?
    private var logBuffer: String = ""

    // Menu items that need state updates
    private var startItem: NSMenuItem!
    private var stopItem: NSMenuItem!
    private var statusMenuItem: NSMenuItem!
    private var mlxStartItem: NSMenuItem!
    private var mlxStopItem: NSMenuItem!
    private var mlxStatusItem: NSMenuItem!
    private var mlxProcess: Process?

    // Process scanning
    private var processMenuItems: [NSMenuItem] = []
    private var scanTimer: Timer?
    private var memoryMenuItem: NSMenuItem!

    // Build progress
    private var spinTimer: Timer?
    private var spinFrame: Int = 0
    private let spinFrames = ["◐", "◓", "◑", "◒"]

    private let projectDir = (ProcessInfo.processInfo.environment["SOCRATIC_DIR"]
        ?? NSString(string: "~/socratic-tuner").expandingTildeInPath)

    // MARK: - State enum

    private enum ServerState {
        case stopped
        case building
        case running
        case failed(Int32)  // exit code

        var isBuilding: Bool {
            if case .building = self { return true }
            return false
        }
    }

    private var serverState: ServerState = .stopped

    func applicationDidFinishLaunching(_ notification: Notification) {
        statusItem = NSStatusBar.system.statusItem(withLength: NSStatusItem.variableLength)
        setIcon(state: .stopped)
        buildMenu()

        // Detect already-running servers
        detectExistingServers()

        // Scan for ML processes every 5 seconds
        scanTimer = Timer.scheduledTimer(withTimeInterval: 5.0, repeats: true) { [weak self] _ in
            self?.refreshProcessList()
        }
        refreshProcessList()
    }

    /// Check if Tauri dev server or MLX server are already running on launch
    private func detectExistingServers() {
        // Check for Tauri dev server
        if isTauriRunning() {
            transitionTo(.running, phase: "")
            appendLog("Detected existing Tauri dev server.\n")
        }

        // Check for MLX/Socratic server on port 8081
        if portInUse(8081) {
            updateMLXStatus(running: true)
            let existing = existingServerOnPort(8081)
            let who = existing.map { "\($0.name) \($0.detail)" } ?? "unknown"
            mlxStatusItem.title = "MLX: Running (8081)"
            appendLog("Detected existing MLX server: \(who)\n")
        }
    }

    private func isTauriRunning() -> Bool {
        let pipe = Pipe()
        let proc = Process()
        proc.executableURL = URL(fileURLWithPath: "/usr/bin/pgrep")
        proc.arguments = ["-f", "socratic-tuner.*tauri"]
        proc.standardOutput = pipe
        proc.standardError = FileHandle.nullDevice
        do {
            try proc.run()
            proc.waitUntilExit()
        } catch { return false }

        // Also check for the compiled binary directly
        let pipe2 = Pipe()
        let proc2 = Process()
        proc2.executableURL = URL(fileURLWithPath: "/usr/bin/pgrep")
        proc2.arguments = ["-f", "shared-target/debug/socratic-tuner"]
        proc2.standardOutput = pipe2
        proc2.standardError = FileHandle.nullDevice
        do {
            try proc2.run()
            proc2.waitUntilExit()
        } catch { return false }

        return proc.terminationStatus == 0 || proc2.terminationStatus == 0
    }

    private func setIcon(state: ServerState) {
        guard let button = statusItem.button else { return }
        switch state {
        case .stopped:
            button.title = ""
            button.image = NSImage(systemSymbolName: "brain.head.profile",
                                   accessibilityDescription: "Socratic Tuner")
            button.image?.size = NSSize(width: 18, height: 18)
            button.image?.isTemplate = true
        case .building:
            button.image = nil
        case .running:
            button.title = ""
            button.image = NSImage(systemSymbolName: "brain.head.profile.fill",
                                   accessibilityDescription: "Socratic Tuner (Running)")
            button.image?.size = NSSize(width: 18, height: 18)
            button.image?.isTemplate = true
        case .failed:
            button.title = ""
            button.image = NSImage(systemSymbolName: "exclamationmark.brain",
                                   accessibilityDescription: "Socratic Tuner (Failed)")
            button.image?.size = NSSize(width: 18, height: 18)
            button.image?.isTemplate = true
        }
    }

    private func startSpinner() {
        spinFrame = 0
        spinTimer?.invalidate()
        spinTimer = Timer.scheduledTimer(withTimeInterval: 0.25, repeats: true) { [weak self] _ in
            guard let self = self else { return }
            self.statusItem.button?.title = self.spinFrames[self.spinFrame % self.spinFrames.count]
            self.spinFrame += 1
        }
    }

    private func stopSpinner() {
        spinTimer?.invalidate()
        spinTimer = nil
        statusItem.button?.title = ""
    }

    private func buildMenu() {
        let menu = NSMenu()
        menu.delegate = self

        // Memory header
        memoryMenuItem = NSMenuItem(title: "Memory: ...", action: nil, keyEquivalent: "")
        memoryMenuItem.isEnabled = false
        menu.addItem(memoryMenuItem)

        menu.addItem(NSMenuItem.separator())

        // Tauri section
        statusMenuItem = NSMenuItem(title: "Tauri: Stopped", action: nil, keyEquivalent: "")
        statusMenuItem.isEnabled = false
        menu.addItem(statusMenuItem)

        startItem = NSMenuItem(title: "Start Dev Server", action: #selector(startServer),
                               keyEquivalent: "s")
        startItem.keyEquivalentModifierMask = [.command]
        startItem.target = self
        menu.addItem(startItem)

        stopItem = NSMenuItem(title: "Stop Dev Server", action: #selector(stopServer),
                              keyEquivalent: "x")
        stopItem.keyEquivalentModifierMask = [.command]
        stopItem.target = self
        stopItem.isEnabled = false
        menu.addItem(stopItem)

        menu.addItem(NSMenuItem.separator())

        // MLX section
        mlxStatusItem = NSMenuItem(title: "MLX: Stopped", action: nil, keyEquivalent: "")
        mlxStatusItem.isEnabled = false
        menu.addItem(mlxStatusItem)

        mlxStartItem = NSMenuItem(title: "Start MLX Server", action: #selector(startMLX),
                                  keyEquivalent: "m")
        mlxStartItem.keyEquivalentModifierMask = [.command]
        mlxStartItem.target = self
        menu.addItem(mlxStartItem)

        mlxStopItem = NSMenuItem(title: "Stop MLX Server", action: #selector(stopMLX),
                                 keyEquivalent: "")
        mlxStopItem.target = self
        mlxStopItem.isEnabled = false
        menu.addItem(mlxStopItem)

        menu.addItem(NSMenuItem.separator())

        // Running processes header (dynamic)
        let processHeader = NSMenuItem(title: "Running ML Processes", action: nil, keyEquivalent: "")
        processHeader.isEnabled = false
        processHeader.tag = 900
        menu.addItem(processHeader)

        // Placeholder — filled by refreshProcessList
        let noProcesses = NSMenuItem(title: "  (scanning...)", action: nil, keyEquivalent: "")
        noProcesses.isEnabled = false
        noProcesses.tag = 901
        menu.addItem(noProcesses)

        menu.addItem(NSMenuItem.separator())

        let killAllItem = NSMenuItem(title: "Kill All ML Processes", action: #selector(killAllML),
                                     keyEquivalent: "k")
        killAllItem.keyEquivalentModifierMask = [.command, .shift]
        killAllItem.target = self
        killAllItem.tag = 902
        menu.addItem(killAllItem)

        menu.addItem(NSMenuItem.separator())

        let logItem = NSMenuItem(title: "Show Log", action: #selector(showLog), keyEquivalent: "l")
        logItem.keyEquivalentModifierMask = [.command]
        logItem.target = self
        menu.addItem(logItem)

        let runTestsItem = NSMenuItem(title: "Run Tests", action: #selector(runTests),
                                      keyEquivalent: "t")
        runTestsItem.keyEquivalentModifierMask = [.command]
        runTestsItem.target = self
        menu.addItem(runTestsItem)

        menu.addItem(NSMenuItem.separator())

        let quitItem = NSMenuItem(title: "Quit", action: #selector(quit), keyEquivalent: "q")
        quitItem.target = self
        menu.addItem(quitItem)

        statusItem.menu = menu
    }

    // MARK: - Process Scanning

    private func discoverMLProcesses() -> [MLProcess] {
        let pipe = Pipe()
        let proc = Process()
        proc.executableURL = URL(fileURLWithPath: "/bin/ps")
        proc.arguments = ["aux"]
        proc.standardOutput = pipe
        proc.standardError = FileHandle.nullDevice

        do { try proc.run() } catch { return [] }
        proc.waitUntilExit()

        let data = pipe.fileHandleForReading.readDataToEndOfFile()
        guard let output = String(data: data, encoding: .utf8) else { return [] }

        var processes: [MLProcess] = []

        for line in output.split(separator: "\n") {
            let str = String(line)

            // Skip non-matching lines
            guard str.contains("python") || str.contains("Python") || str.contains("mlx") || str.contains("node") else { continue }
            guard str.contains("server.py") || str.contains("mlx_lm") || str.contains("socratic_server") || str.contains("tsc") else { continue }
            guard !str.contains("grep") else { continue }

            let cols = str.split(separator: " ", maxSplits: 10, omittingEmptySubsequences: true)
            guard cols.count >= 11 else { continue }

            let pid = pid_t(cols[1]) ?? 0
            let rssMB = (Int(cols[5]) ?? 0) / 1024
            let cmdFull = String(cols[10...].joined(separator: " "))

            // Classify
            let (name, detail) = classifyProcess(cmdFull)
            if !name.isEmpty {
                processes.append(MLProcess(pid: pid, name: name, detail: detail, rssMB: rssMB))
            }
        }

        return processes.sorted { $0.rssMB > $1.rssMB }
    }

    private func classifyProcess(_ cmd: String) -> (String, String) {
        if cmd.contains("socratic_server.py") {
            let model = extractArg(cmd, flag: "--model") ?? "unknown"
            let port = extractArg(cmd, flag: "--port") ?? "8081"
            return ("Socratic Server", ":\(port) \(shortModel(model))")
        }
        if cmd.contains("mlx_lm.server") || cmd.contains("mlx_lm/server") {
            let model = extractArg(cmd, flag: "--model") ?? "unknown"
            let port = extractArg(cmd, flag: "--port") ?? "8080"
            return ("MLX Server", ":\(port) \(shortModel(model))")
        }
        if cmd.contains("oracle-70b/mlx-server.py") {
            return ("Oracle 70B", "code-oracle")
        }
        if cmd.contains("semantic-index/server.py") {
            return ("Semantic Index", "code-oracle")
        }
        if cmd.contains("sme-matrix/server.py") {
            return ("SME Matrix", "code-oracle")
        }
        if cmd.contains("metal-compute/server.py") {
            return ("Metal Compute", "code-oracle")
        }
        if cmd.contains("ruski/server.py") {
            return ("Ruski Server", "")
        }
        if cmd.contains("tsc") && cmd.contains("--watch") {
            return ("TSC Watch", "mlx-server")
        }
        return ("", "")
    }

    private func shortModel(_ model: String) -> String {
        // "mlx-community/Llama-3.3-70B-Instruct-4bit" → "Llama-3.3-70B-4bit"
        let parts = model.split(separator: "/")
        let name = parts.count > 1 ? String(parts[1]) : model
        return name.replacingOccurrences(of: "Instruct-", with: "")
             .replacingOccurrences(of: "mlx-community/", with: "")
    }

    private func extractArg(_ cmd: String, flag: String) -> String? {
        guard let range = cmd.range(of: flag + " ") else { return nil }
        let rest = cmd[range.upperBound...]
        return String(rest.prefix(while: { $0 != " " && $0 != "\n" }))
    }

    private func getMemoryInfo() -> String {
        let pipe = Pipe()
        let proc = Process()
        proc.executableURL = URL(fileURLWithPath: "/usr/bin/top")
        proc.arguments = ["-l", "1", "-s", "0"]
        proc.standardOutput = pipe
        proc.standardError = FileHandle.nullDevice

        do { try proc.run() } catch { return "Memory: ?" }
        proc.waitUntilExit()

        let data = pipe.fileHandleForReading.readDataToEndOfFile()
        guard let output = String(data: data, encoding: .utf8) else { return "Memory: ?" }

        for line in output.split(separator: "\n") {
            if line.contains("PhysMem:") {
                // "PhysMem: 82G used (5073M wired, 1791M compressor), 45G unused."
                let str = String(line).trimmingCharacters(in: .whitespaces)
                return str
            }
        }
        return "Memory: ?"
    }

    private func refreshProcessList() {
        guard let menu = statusItem.menu else { return }

        // Do heavy work (ps, top) off the main thread
        DispatchQueue.global(qos: .userInitiated).async { [weak self] in
            let memInfo = self?.getMemoryInfo() ?? "Memory: ?"
            let processes = self?.discoverMLProcesses() ?? []

            DispatchQueue.main.async {
                guard let self = self else { return }
                self.memoryMenuItem.title = memInfo
                self.applyProcessList(menu: menu, processes: processes)
            }
        }
    }

    private func applyProcessList(menu: NSMenu, processes: [MLProcess]) {
        // Remove old dynamic process items (tag 901)
        processMenuItems.forEach { menu.removeItem($0) }
        processMenuItems.removeAll()

        // Find insertion point (after tag 900 header)
        guard let headerIndex = menu.items.firstIndex(where: { $0.tag == 900 }) else { return }
        var insertIdx = headerIndex + 1

        if processes.isEmpty {
            let item = NSMenuItem(title: "  (none)", action: nil, keyEquivalent: "")
            item.isEnabled = false
            item.tag = 901
            menu.insertItem(item, at: insertIdx)
            processMenuItems.append(item)
        } else {
            for p in processes {
                let sizeStr = p.rssMB >= 1024
                    ? String(format: "%.1f GB", Double(p.rssMB) / 1024.0)
                    : "\(p.rssMB) MB"

                let title = "  \(p.name) \(p.detail) (\(sizeStr))"
                let item = NSMenuItem(title: title, action: #selector(killProcess(_:)),
                                      keyEquivalent: "")
                item.target = self
                item.tag = 901
                item.representedObject = p.pid as AnyObject
                // Submenu with Kill option
                let sub = NSMenu()
                let killItem = NSMenuItem(title: "Kill (PID \(p.pid))",
                                          action: #selector(killProcess(_:)), keyEquivalent: "")
                killItem.target = self
                killItem.representedObject = p.pid as AnyObject
                sub.addItem(killItem)
                item.submenu = sub

                menu.insertItem(item, at: insertIdx)
                processMenuItems.append(item)
                insertIdx += 1
            }

            // Update Kill All title with count
            if let killAll = menu.items.first(where: { $0.tag == 902 }) {
                let totalMB = processes.reduce(0) { $0 + $1.rssMB }
                let totalStr = totalMB >= 1024
                    ? String(format: "%.1f GB", Double(totalMB) / 1024.0)
                    : "\(totalMB) MB"
                killAll.title = "Kill All ML Processes (\(processes.count), \(totalStr))"
            }
        }
    }

    @objc private func killProcess(_ sender: NSMenuItem) {
        guard let pid = sender.representedObject as? pid_t else { return }
        kill(pid, SIGTERM)
        appendLog("Sent SIGTERM to PID \(pid)\n")

        // Force kill after 2 seconds
        DispatchQueue.main.asyncAfter(deadline: .now() + 2.0) { [weak self] in
            // Check if still running
            if kill(pid, 0) == 0 {
                kill(pid, SIGKILL)
                self?.appendLog("Force killed PID \(pid)\n")
            }
            self?.refreshProcessList()
        }

        // Immediate refresh
        DispatchQueue.main.asyncAfter(deadline: .now() + 0.5) { [weak self] in
            self?.refreshProcessList()
        }
    }

    @objc private func killAllML() {
        let processes = discoverMLProcesses()
        for p in processes {
            kill(p.pid, SIGTERM)
            appendLog("Sent SIGTERM to \(p.name) (PID \(p.pid))\n")
        }

        DispatchQueue.main.asyncAfter(deadline: .now() + 2.0) { [weak self] in
            let remaining = self?.discoverMLProcesses() ?? []
            for p in remaining {
                kill(p.pid, SIGKILL)
                self?.appendLog("Force killed \(p.name) (PID \(p.pid))\n")
            }
            self?.refreshProcessList()
        }
    }

    // MARK: - Output Parsing (detect build phases)

    private func parseOutput(_ text: String) {
        if text.contains("Compiling socratic-tuner") || text.contains("Compiling socratic_tuner") {
            transitionTo(.building, phase: "Compiling Rust...")
        } else if text.contains("Compiling ") {
            if serverState.isBuilding {
                if let range = text.range(of: "Compiling ") {
                    let rest = text[range.upperBound...]
                    let crateName = rest.prefix(while: { $0 != " " && $0 != "\n" })
                    statusMenuItem.title = "Building: \(crateName)"
                }
            }
        } else if text.contains("Finished") && text.contains("target") {
            transitionTo(.building, phase: "Compiled. Starting...")
        } else if text.contains("Running `") || text.contains("VITE") || text.contains("ready in") {
            transitionTo(.building, phase: "Vite starting...")
        } else if text.contains("Local:") && text.contains("http") {
            transitionTo(.running, phase: "")
        } else if text.contains("App running") || text.contains("Listening on") {
            transitionTo(.running, phase: "")
        }

        if text.contains("Server ready at") {
            updateMLXStatus(running: true)
            mlxStatusItem.title = "MLX: Ready (8081)"
        } else if text.contains("Model loaded in") {
            mlxStatusItem.title = "MLX: Model loaded"
        } else if text.contains("Loading model:") {
            mlxStatusItem.title = "MLX: Loading model..."
        }
    }

    private func transitionTo(_ state: ServerState, phase: String) {
        serverState = state

        switch state {
        case .stopped:
            stopSpinner()
            setIcon(state: .stopped)
            statusMenuItem.title = "Tauri: Stopped"
            startItem.isEnabled = true
            stopItem.isEnabled = false

        case .building:
            if spinTimer == nil { startSpinner() }
            setIcon(state: .building)
            statusMenuItem.title = phase.isEmpty ? "Tauri: Building..." : phase
            startItem.isEnabled = false
            stopItem.isEnabled = true

        case .running:
            stopSpinner()
            setIcon(state: .running)
            statusMenuItem.title = "Tauri: Running"
            startItem.isEnabled = false
            stopItem.isEnabled = true

        case .failed(let code):
            stopSpinner()
            setIcon(state: state)
            statusMenuItem.title = "Tauri: Failed (exit \(code))"
            startItem.isEnabled = true   // let them retry
            stopItem.isEnabled = false
        }
    }

    // MARK: - Tauri Dev Server

    @objc private func startServer() {
        guard process == nil else { return }

        appendLog("Starting Tauri dev server...\n")
        transitionTo(.building, phase: "Starting npm...")

        let proc = Process()
        proc.executableURL = URL(fileURLWithPath: "/bin/zsh")
        proc.arguments = ["-l", "-c", "cd \(projectDir) && npm run tauri dev 2>&1"]
        proc.environment = ProcessInfo.processInfo.environment

        let pipe = Pipe()
        proc.standardOutput = pipe
        proc.standardError = pipe
        outputPipe = pipe

        pipe.fileHandleForReading.readabilityHandler = { [weak self] handle in
            let data = handle.availableData
            guard !data.isEmpty, let text = String(data: data, encoding: .utf8) else { return }
            DispatchQueue.main.async {
                self?.appendLog(text)
                self?.parseOutput(text)
            }
        }

        proc.terminationHandler = { [weak self] terminated in
            let code = terminated.terminationStatus
            DispatchQueue.main.async {
                self?.process = nil
                self?.outputPipe = nil
                if code != 0 {
                    self?.transitionTo(.failed(code), phase: "")
                    self?.appendLog("\n--- Dev server failed (exit \(code)) ---\n")
                    self?.showLog()  // auto-show log so user can see what went wrong
                } else {
                    self?.transitionTo(.stopped, phase: "")
                    self?.appendLog("\n--- Dev server stopped ---\n")
                }
            }
        }

        do {
            try proc.run()
            process = proc
            appendLog("PID: \(proc.processIdentifier)\n")
        } catch {
            appendLog("Failed to start: \(error.localizedDescription)\n")
            transitionTo(.stopped, phase: "")
        }
    }

    @objc private func stopServer() {
        guard let proc = process, proc.isRunning else { return }
        appendLog("Stopping dev server...\n")

        let pgid = proc.processIdentifier
        kill(-pgid, SIGTERM)

        DispatchQueue.main.asyncAfter(deadline: .now() + 2.0) { [weak self] in
            if let p = self?.process, p.isRunning {
                kill(-pgid, SIGKILL)
                self?.appendLog("Force killed.\n")
            }
        }
    }

    // MARK: - MLX Server

    /// Check if a port is already bound.
    private func portInUse(_ port: UInt16) -> Bool {
        let sock = socket(AF_INET, SOCK_STREAM, 0)
        guard sock >= 0 else { return false }
        defer { close(sock) }

        var addr = sockaddr_in()
        addr.sin_family = sa_family_t(AF_INET)
        addr.sin_port = port.bigEndian
        addr.sin_addr.s_addr = inet_addr("127.0.0.1")

        let result = withUnsafePointer(to: &addr) { ptr in
            ptr.withMemoryRebound(to: sockaddr.self, capacity: 1) { sockPtr in
                connect(sock, sockPtr, socklen_t(MemoryLayout<sockaddr_in>.size))
            }
        }
        return result == 0
    }

    /// Find an existing ML server process on the given port.
    private func existingServerOnPort(_ port: UInt16) -> MLProcess? {
        discoverMLProcesses().first { $0.detail.contains(":\(port)") }
    }

    @objc private func startMLX() {
        guard mlxProcess == nil else { return }

        // Block if port 8081 is already in use
        if portInUse(8081) {
            let existing = existingServerOnPort(8081)
            let who = existing.map { "\($0.name) (PID \(existing!.pid))" } ?? "unknown process"
            appendLog("Port 8081 already in use by \(who) — cannot start another MLX server.\n")
            mlxStatusItem.title = "MLX: Port 8081 in use"

            let alert = NSAlert()
            alert.messageText = "Port 8081 Already In Use"
            alert.informativeText = "An MLX server is already running (\(who)).\n\nKill it first, or use a different port."
            alert.alertStyle = .warning
            alert.addButton(withTitle: "Kill Existing & Start")
            alert.addButton(withTitle: "Cancel")
            NSApp.activate(ignoringOtherApps: true)

            if alert.runModal() == .alertFirstButtonReturn {
                // Kill whatever is on 8081
                if let proc = existing {
                    kill(proc.pid, SIGTERM)
                    appendLog("Killed \(proc.name) (PID \(proc.pid))\n")
                } else {
                    // Fallback: lsof the port
                    let lsof = Process()
                    lsof.executableURL = URL(fileURLWithPath: "/usr/sbin/lsof")
                    lsof.arguments = ["-ti:8081"]
                    let pipe = Pipe()
                    lsof.standardOutput = pipe
                    do {
                        try lsof.run()
                        lsof.waitUntilExit()
                        let data = pipe.fileHandleForReading.readDataToEndOfFile()
                        if let pids = String(data: data, encoding: .utf8) {
                            for pidStr in pids.split(separator: "\n") {
                                if let pid = pid_t(pidStr.trimmingCharacters(in: .whitespaces)) {
                                    kill(pid, SIGTERM)
                                    appendLog("Killed PID \(pid) on port 8081\n")
                                }
                            }
                        }
                    } catch {}
                }

                // Wait for port to free, then start
                DispatchQueue.main.asyncAfter(deadline: .now() + 1.5) { [weak self] in
                    self?.doStartMLX()
                }
            }
            return
        }

        doStartMLX()
    }

    private func doStartMLX() {
        appendLog("Starting MLX server...\n")
        mlxStatusItem.title = "MLX: Starting..."
        mlxStartItem.isEnabled = false
        mlxStopItem.isEnabled = true

        let proc = Process()
        proc.executableURL = URL(fileURLWithPath: "/bin/zsh")

        let mlxScript = NSString(string: "~/mlx-fork/mlx-lm/socratic_server.py")
            .expandingTildeInPath
        let model = ProcessInfo.processInfo.environment["SOCRATIC_MODEL"]
            ?? "mlx-community/Llama-3.2-1B-Instruct-4bit"

        proc.arguments = ["-l", "-c", "python3 \(mlxScript) --model \(model) --port 8081 2>&1"]
        proc.environment = ProcessInfo.processInfo.environment

        let pipe = Pipe()
        proc.standardOutput = pipe
        proc.standardError = pipe

        pipe.fileHandleForReading.readabilityHandler = { [weak self] handle in
            let data = handle.availableData
            guard !data.isEmpty, let text = String(data: data, encoding: .utf8) else { return }
            DispatchQueue.main.async {
                self?.appendLog("[MLX] \(text)")
                self?.parseOutput(text)
            }
        }

        proc.terminationHandler = { [weak self] _ in
            DispatchQueue.main.async {
                self?.mlxProcess = nil
                self?.updateMLXStatus(running: false)
                self?.appendLog("\n--- MLX server stopped ---\n")
            }
        }

        do {
            try proc.run()
            mlxProcess = proc
            appendLog("MLX PID: \(proc.processIdentifier)\n")
        } catch {
            appendLog("Failed to start MLX: \(error.localizedDescription)\n")
            updateMLXStatus(running: false)
        }
    }

    @objc private func stopMLX() {
        guard let proc = mlxProcess, proc.isRunning else { return }
        appendLog("Stopping MLX server...\n")

        let pgid = proc.processIdentifier
        kill(-pgid, SIGTERM)

        DispatchQueue.main.asyncAfter(deadline: .now() + 2.0) { [weak self] in
            if let p = self?.mlxProcess, p.isRunning {
                kill(-pgid, SIGKILL)
                self?.appendLog("MLX force killed.\n")
            }
        }
    }

    private func updateMLXStatus(running: Bool) {
        if running {
            mlxStatusItem.title = "MLX: Running (8081)"
            mlxStartItem.isEnabled = false
            mlxStopItem.isEnabled = true
        } else {
            mlxStatusItem.title = "MLX: Stopped"
            mlxStartItem.isEnabled = true
            mlxStopItem.isEnabled = false
        }
    }

    // MARK: - Run Tests

    @objc private func runTests() {
        appendLog("\n--- Running tests ---\n")
        showLog()

        DispatchQueue.global().async { [weak self] in
            guard let self = self else { return }
            let proc = Process()
            proc.executableURL = URL(fileURLWithPath: "/bin/zsh")
            proc.arguments = ["-l", "-c", "cd \(self.projectDir)/src-tauri && cargo test 2>&1"]
            proc.environment = ProcessInfo.processInfo.environment

            let pipe = Pipe()
            proc.standardOutput = pipe
            proc.standardError = pipe

            pipe.fileHandleForReading.readabilityHandler = { [weak self] handle in
                let data = handle.availableData
                guard !data.isEmpty, let text = String(data: data, encoding: .utf8) else { return }
                DispatchQueue.main.async { self?.appendLog(text) }
            }

            do {
                try proc.run()
                proc.waitUntilExit()
                let code = proc.terminationStatus
                DispatchQueue.main.async {
                    self.appendLog("\n--- Tests finished (exit \(code)) ---\n")
                }
            } catch {
                DispatchQueue.main.async {
                    self.appendLog("Failed to run tests: \(error.localizedDescription)\n")
                }
            }
        }
    }

    // MARK: - Log Window

    @objc private func showLog() {
        if let w = logWindow {
            w.makeKeyAndOrderFront(nil)
            NSApp.activate(ignoringOtherApps: true)
            return
        }

        let window = NSWindow(
            contentRect: NSRect(x: 200, y: 200, width: 700, height: 500),
            styleMask: [.titled, .closable, .resizable, .miniaturizable],
            backing: .buffered,
            defer: false
        )
        window.title = "Socratic Tuner — Log"
        window.isReleasedWhenClosed = false

        let scrollView = NSScrollView(frame: window.contentView!.bounds)
        scrollView.autoresizingMask = [.width, .height]
        scrollView.hasVerticalScroller = true

        let textView = NSTextView(frame: scrollView.bounds)
        textView.autoresizingMask = [.width]
        textView.isEditable = false
        textView.isSelectable = true
        textView.font = NSFont.monospacedSystemFont(ofSize: 12, weight: .regular)
        textView.backgroundColor = NSColor(white: 0.1, alpha: 1.0)
        textView.textColor = NSColor(white: 0.9, alpha: 1.0)
        textView.textContainerInset = NSSize(width: 8, height: 8)
        textView.string = logBuffer

        scrollView.documentView = textView
        window.contentView = scrollView

        logTextView = textView
        logWindow = window

        window.makeKeyAndOrderFront(nil)
        NSApp.activate(ignoringOtherApps: true)
    }

    private func appendLog(_ text: String) {
        logBuffer += text
        if logBuffer.count > 500_000 {
            logBuffer = String(logBuffer.suffix(400_000))
        }

        if let tv = logTextView {
            tv.string = logBuffer
            tv.scrollToEndOfDocument(nil)
        }
    }

    // MARK: - Quit

    @objc private func quit() {
        stopSpinner()
        scanTimer?.invalidate()

        if let proc = process, proc.isRunning {
            kill(-proc.processIdentifier, SIGTERM)
        }
        if let proc = mlxProcess, proc.isRunning {
            kill(-proc.processIdentifier, SIGTERM)
        }

        DispatchQueue.main.asyncAfter(deadline: .now() + 0.5) {
            NSApp.terminate(nil)
        }
    }
}

// MARK: - NSMenuDelegate (refresh on open)

extension SocraticMenuBar: NSMenuDelegate {
    func menuWillOpen(_ menu: NSMenu) {
        refreshProcessList()
    }
}

// MARK: - Main

let app = NSApplication.shared
app.setActivationPolicy(.accessory)
let delegate = SocraticMenuBar()
app.delegate = delegate
app.run()
