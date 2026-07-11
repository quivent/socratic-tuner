// Lambda Cloud API client
// Docs: https://docs.lambda.ai/api/cloud

const API_BASE = 'https://cloud.lambdalabs.com/api/v1';

export interface LambdaInstanceType {
  name: string;           // e.g. "gpu_1x_gh200"
  description: string;    // e.g. "1x GH200 (96 GB)"
}

export interface LambdaInstance {
  id: string;
  name: string | null;
  ip: string | null;
  status: 'active' | 'booting' | 'unhealthy' | 'terminated';
  instance_type: LambdaInstanceType;
  region: { name: string; description: string };
  hostname: string | null;
  jupyter_token: string | null;
  jupyter_url: string | null;
}

export interface LambdaSyncResult {
  instances: LambdaInstance[];
  active: LambdaInstance[];
  error?: string;
}

/** Fetch all instances from Lambda Cloud. */
export async function fetchLambdaInstances(apiKey: string): Promise<LambdaSyncResult> {
  try {
    const res = await fetch(`${API_BASE}/instances`, {
      headers: { 'Authorization': `Bearer ${apiKey}` },
      signal: AbortSignal.timeout(10_000),
    });

    if (!res.ok) {
      const text = await res.text().catch(() => '');
      if (res.status === 401 || res.status === 403) {
        return { instances: [], active: [], error: 'Invalid API key' };
      }
      return { instances: [], active: [], error: `Lambda API ${res.status}: ${text}` };
    }

    const json = await res.json();
    // API returns { data: [...] }
    const instances: LambdaInstance[] = json.data ?? json ?? [];
    const active = instances.filter(i => i.status === 'active' && i.ip);

    return { instances, active };
  } catch (e) {
    return { instances: [], active: [], error: String(e) };
  }
}
