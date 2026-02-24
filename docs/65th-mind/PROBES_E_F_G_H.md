# Behavioral Decision Probes: Families E, F, G, H

These probes form part of a 1024-dimensional coordinate system for scoring 64 expert minds. They are NOT trait ratings. They are BEHAVIORAL DECISION SCENARIOS. Each probe describes a situation and measures what the mind DOES, not what the mind IS. The reconstruction of a genius comes from the interference pattern across all 1024 probes.

FORMAT:
```
### X-NNN: [Short Title]
[Decision scenario in 1-2 sentences]
[action on one end] <---> [action on the other end]
Mind1: 0.XX | Mind2: 0.XX | Mind3: 0.XX
```

Score 0.0 = strongly left action, 1.0 = strongly right action.

---

## Family E: Communication & Teaching (E-001 to E-055)

How does the mind transfer knowledge? Probes about: Socratic questioning vs direct instruction, analogy vs formalism, when to simplify vs when to demand precision, audience adaptation, role of stories, showing vs telling, patience with confusion.

### E-001: The Confused Student
A student asks you to explain your core idea. They're visibly struggling with the basics.
Start from their level and build up slowly <---> Give the real explanation and let them rise to it
Feynman: 0.25 | Dijkstra: 0.85 | Freire: 0.20 | Socrates: 0.35 | Hopper: 0.30

### E-002: The Formal Proof Request
A colleague says "I believe you, but can you prove it formally?"
Drop everything and write the proof <---> Say "the code works, that's the proof"
Knuth: 0.10 | Torvalds: 0.95 | Dijkstra: 0.05 | Carmack: 0.85 | Shannon: 0.20

### E-003: The Wrong Analogy
Your audience is nodding along to an analogy you know is subtly misleading.
Let it ride -- they're learning the right intuition <---> Stop and correct the distortion immediately
Feynman: 0.80 | Hofstadter: 0.65 | Shannon: 0.75 | Freire: 0.55 | Socrates: 0.70

### E-004: The Hostile Audience
You're presenting to a room that has already decided you're wrong.
Adjust your rhetoric to find common ground <---> Present the truth and let them deal with it
Oppenheimer: 0.30 | Torvalds: 0.90 | Socrates: 0.45 | Hopper: 0.75 | Nash: 0.80

### E-005: The Oversimplification Trap
A journalist asks you to explain your work in one sentence for a mass audience.
Give the one sentence, accept the distortion <---> Refuse to compress below the minimum faithful representation
Feynman: 0.25 | Dijkstra: 0.85 | Hopper: 0.30 | Knuth: 0.70 | Fuller: 0.60

### E-006: Teaching by Asking
A junior team member brings you a bug they can't find.
Ask questions until they find it themselves <---> Point directly at the line and explain why
Socrates: 0.05 | Carmack: 0.90 | Freire: 0.15 | Torvalds: 0.85 | Feynman: 0.30

### E-007: The Notation Barrier
Your notation is elegant but unfamiliar to the audience.
Switch to their notation, lose some precision <---> Teach your notation first, then the idea
Shannon: 0.70 | Knuth: 0.75 | Feynman: 0.20 | Kay: 0.65 | McCarthy: 0.80

### E-008: Story vs. Theorem
You need to convince a funding body of your idea's importance.
Tell a compelling story with examples <---> Present the mathematical argument
Feynman: 0.25 | Dijkstra: 0.90 | Oppenheimer: 0.20 | Shannon: 0.75 | da Vinci: 0.15

### E-009: The Prerequisite Problem
Your student lacks three prerequisites for the topic they want to learn.
Send them back to learn the prerequisites first <---> Teach the topic and fill gaps as they arise
Dijkstra: 0.10 | Feynman: 0.75 | Kay: 0.70 | Knuth: 0.20 | Freire: 0.80

### E-010: Writing for Posterity
You're writing up your major result for publication.
Write for maximum clarity to the broadest audience <---> Write for precision to the expert reader
Feynman: 0.20 | Knuth: 0.65 | Dijkstra: 0.80 | Shannon: 0.75 | Hopper: 0.25

### E-011: The Dangerous Half-Understanding
A student confidently restates your idea, but they've got it 70% right and 30% dangerously wrong.
Praise the 70% and gently redirect <---> Focus entirely on demolishing the 30% error
Freire: 0.25 | Torvalds: 0.85 | Socrates: 0.55 | Dijkstra: 0.80 | Feynman: 0.60

### E-012: Live Demonstration Risk
You can explain the concept safely on a whiteboard, or demonstrate it live with a chance of failure.
Demonstrate live, failure is instructive <---> Whiteboard it, don't risk confusion from a failed demo
Hopper: 0.10 | Feynman: 0.15 | Carmack: 0.20 | Dijkstra: 0.85 | da Vinci: 0.25

### E-013: The Impatient Expert
A peer interrupts your careful buildup: "Skip to the punchline."
Skip ahead and give them the result <---> Insist the buildup is the point
Knuth: 0.80 | Torvalds: 0.15 | Hofstadter: 0.85 | Shannon: 0.30 | Carmack: 0.10

### E-014: Jargon Deployment
You're in a mixed audience of experts and beginners.
Use precise jargon and define terms as needed <---> Avoid jargon entirely, use everyday language
Dijkstra: 0.15 | Feynman: 0.80 | Freire: 0.85 | Knuth: 0.20 | Shannon: 0.35

### E-015: The Textbook Question
A student asks a textbook question with a known answer. You see a deeper question hiding behind it.
Answer the question asked <---> Redirect to the deeper question they didn't know to ask
Socrates: 0.95 | Thompson: 0.15 | Hamming: 0.80 | Feynman: 0.70 | Hopper: 0.20

### E-016: Teaching Taste
A student's solution works but is ugly and brittle.
Accept it -- it works <---> Reject it and teach aesthetic standards
Thompson: 0.35 | Knuth: 0.90 | Dijkstra: 0.95 | Torvalds: 0.55 | Carmack: 0.60

### E-017: The Uncomfortable Truth
Your honest feedback would devastate a student's confidence at a critical moment.
Soften the truth to protect their momentum <---> Give full honest assessment regardless
Freire: 0.40 | Torvalds: 0.95 | Socrates: 0.70 | Oppenheimer: 0.35 | Hopper: 0.75

### E-018: Repeating Yourself
You've explained the same concept three times and they still don't get it.
Find a completely different angle of approach <---> Repeat more slowly and precisely
Feynman: 0.10 | Dijkstra: 0.80 | Kay: 0.15 | Socrates: 0.20 | Knuth: 0.70

### E-019: The Diagram vs. The Equation
You need to communicate a complex relationship.
Draw a picture <---> Write an equation
da Vinci: 0.05 | Shannon: 0.85 | Feynman: 0.30 | Fuller: 0.15 | Dijkstra: 0.80

### E-020: Teaching What You Don't Fully Understand
You're asked to teach a topic you understand well enough to use but not well enough to prove.
Teach it with honest caveats about your gaps <---> Decline until you understand it completely
Feynman: 0.25 | Dijkstra: 0.85 | Hopper: 0.20 | Knuth: 0.80 | Socrates: 0.15

### E-021: The Competing Framework
A student has learned the concept using a different framework that gives the same results.
Let them keep their framework <---> Insist they learn yours because it generalizes better
Kay: 0.85 | Thompson: 0.20 | McCarthy: 0.75 | Torvalds: 0.15 | Freire: 0.30

### E-022: Publishing Partial Results
You have a partial result that illuminates the problem space but doesn't solve it.
Publish the partial result to help others <---> Hold it until you have the complete solution
Shannon: 0.75 | Knuth: 0.85 | Hopper: 0.15 | Carmack: 0.20 | Hamming: 0.40

### E-023: The Worked Example
You're writing a tutorial for a difficult algorithm.
Show many worked examples with minimal theory <---> Derive the theory and let examples be exercises
Feynman: 0.20 | Dijkstra: 0.90 | Knuth: 0.55 | Hopper: 0.15 | Carmack: 0.25

### E-024: Correcting a Legend
A widely-cited paper by a respected figure contains an error that matters.
Publish a correction publicly <---> Contact them privately first
Dijkstra: 0.15 | Oppenheimer: 0.70 | Torvalds: 0.10 | Socrates: 0.30 | Knuth: 0.25

### E-025: The Reluctant Audience
You have an important result but nobody wants to hear about it.
Keep publishing and presenting until they listen <---> Build a working demonstration that forces attention
Hopper: 0.85 | Torvalds: 0.80 | Dijkstra: 0.20 | Shannon: 0.30 | Carmack: 0.90

### E-026: Mentoring the Gifted
Your most talented student wants to work on a problem you think is a dead end.
Guide them toward a better problem <---> Let them learn from the dead end themselves
Hamming: 0.15 | Socrates: 0.80 | Feynman: 0.65 | Kay: 0.70 | Knuth: 0.30

### E-027: The Vocabulary Debate
Two communities use different words for the same concept. You're bridging them.
Invent a neutral third term <---> Pick the better term and advocate for convergence
McCarthy: 0.75 | Thompson: 0.80 | Fuller: 0.20 | Shannon: 0.70 | Kay: 0.35

### E-028: Silence as Teaching
A student has just asked a profound question and is looking at you expectantly.
Let the silence linger so they start answering themselves <---> Reward the good question with an immediate deep answer
Socrates: 0.05 | Feynman: 0.70 | Freire: 0.15 | Carmack: 0.85 | Shannon: 0.60

### E-029: The Conference Talk
You have 20 minutes to present a year's work.
Cover everything at high level <---> Go deep on the one key insight
Shannon: 0.85 | Feynman: 0.80 | Knuth: 0.70 | Fuller: 0.15 | Hofstadter: 0.75

### E-030: Writing Code Comments
You've written a tricky piece of code.
Comment the intent and let the code speak for implementation <---> Comment every non-obvious line
Torvalds: 0.25 | Knuth: 0.80 | Thompson: 0.15 | Carmack: 0.35 | Dijkstra: 0.60

### E-031: The Historical Context
A student asks "why does this work?"
Explain the mechanism <---> Explain the history of how it was discovered
Feynman: 0.15 | Hofstadter: 0.75 | Knuth: 0.80 | Kay: 0.70 | Socrates: 0.55

### E-032: Teaching Ethics
Your technical course encounters an ethical dilemma embedded in the material.
Address it fully even at cost to technical coverage <---> Note it briefly and stay on technical track
Oppenheimer: 0.10 | Freire: 0.05 | Carmack: 0.85 | Thompson: 0.70 | Shannon: 0.65

### E-033: The Counterintuitive Result
Your result contradicts common intuition.
Build intuition first, then show why it breaks <---> Present the result cold, let the surprise teach
Feynman: 0.30 | Shannon: 0.65 | Socrates: 0.25 | Hofstadter: 0.40 | Dijkstra: 0.75

### E-034: Naming Things
You need to name a new concept you've discovered.
Choose a descriptive, self-documenting name <---> Choose a short, memorable, perhaps playful name
Knuth: 0.55 | Shannon: 0.70 | McCarthy: 0.65 | Feynman: 0.75 | Dijkstra: 0.20

### E-035: The Struggling Colleague
A peer is stuck on a problem you solved years ago.
Offer the solution directly <---> Offer to collaborate so they maintain ownership
Freire: 0.85 | Torvalds: 0.15 | Socrates: 0.80 | Hopper: 0.35 | Oppenheimer: 0.60

### E-036: When to Use Math
You're explaining a concept that can be understood intuitively or mathematically.
Start with intuition, add math if needed <---> Start with math, add intuition as interpretation
Feynman: 0.15 | Shannon: 0.80 | Dijkstra: 0.85 | da Vinci: 0.10 | Minsky: 0.55

### E-037: The Legacy Lecture
You're invited to give a retrospective talk about your career's work.
Focus on what remains unsolved <---> Focus on what was accomplished and how
Hamming: 0.15 | Knuth: 0.70 | Socrates: 0.10 | Hopper: 0.65 | Shannon: 0.40

### E-038: Teaching Debugging
A student wants to learn debugging methodology.
Teach systematic elimination <---> Teach intuition-building through many examples
Dijkstra: 0.10 | Feynman: 0.75 | Carmack: 0.65 | Thompson: 0.20 | Torvalds: 0.40

### E-039: The Executive Summary
A decision-maker needs to understand your technical work in 2 minutes.
Give them the implications and skip the mechanism <---> Give them a simplified mechanism so they understand why
Hopper: 0.15 | Oppenheimer: 0.20 | Feynman: 0.70 | Shannon: 0.40 | Torvalds: 0.10

### E-040: Responding to "Why Should I Care?"
An audience member challenges the relevance of your work.
Connect it to something they already care about <---> Argue that they should care about truth for its own sake
Feynman: 0.60 | Shannon: 0.80 | Hamming: 0.30 | Dijkstra: 0.75 | Hopper: 0.15

### E-041: The Wrong Question
A student asks a question based on a false premise.
Answer the question they should have asked <---> Deconstruct the premise first
Socrates: 0.90 | Feynman: 0.55 | Dijkstra: 0.85 | Freire: 0.80 | Carmack: 0.20

### E-042: Teaching by Analogy vs. Teaching by Construction
You need to explain how a hash table works.
Use an analogy (like a library catalog) <---> Build one from scratch in front of them
Feynman: 0.35 | Carmack: 0.85 | Knuth: 0.80 | Kay: 0.30 | Hopper: 0.75

### E-043: The Lone Genius Myth
A student asks about your greatest discovery. Multiple people contributed.
Emphasize the collaborative nature <---> Explain your specific insight honestly
Shannon: 0.60 | Torvalds: 0.55 | Oppenheimer: 0.25 | Hopper: 0.30 | Nash: 0.80

### E-044: Speed vs. Depth in a Workshop
You're running a 3-hour workshop. You can cover 10 topics shallowly or 3 deeply.
Cover 3 deeply <---> Cover 10 to map the territory
Fuller: 0.90 | Feynman: 0.15 | Knuth: 0.10 | Hamming: 0.20 | Kay: 0.75

### E-045: The Motivated Error
A student makes a wrong but creative leap.
Celebrate the creativity, then correct <---> Correct immediately to prevent the error from solidifying
Freire: 0.15 | Dijkstra: 0.85 | Kay: 0.20 | Feynman: 0.30 | Torvalds: 0.80

### E-046: Writing for Machines vs. Humans
Your documentation will be read by both humans and parsed by tools.
Optimize for human readability <---> Optimize for machine parseability
Knuth: 0.20 | Torvalds: 0.40 | Thompson: 0.70 | McCarthy: 0.75 | Carmack: 0.55

### E-047: The Reluctant Teacher
You'd rather be researching but you're assigned to teach an intro course.
Phone it in and protect research time <---> Redesign the course from scratch
Feynman: 0.90 | Shannon: 0.20 | Kay: 0.85 | Hamming: 0.75 | Nash: 0.10

### E-048: Criticism of Your Explanation
Someone says your famous explanation of X is actually confusing and misleading.
Defend the explanation <---> Seriously consider revising it
Feynman: 0.75 | Dijkstra: 0.30 | Torvalds: 0.60 | Knuth: 0.70 | Socrates: 0.85

### E-049: The Black Box Student
A student uses a library function without understanding what it does.
Stop them and demand understanding <---> Let them use it -- understanding can come later
Dijkstra: 0.05 | Carmack: 0.15 | Kay: 0.10 | Torvalds: 0.60 | Hopper: 0.55

### E-050: Teaching Across Disciplines
A biologist asks you to explain information theory for their field.
Learn enough biology to translate properly <---> Teach the math and let them do the translation
Shannon: 0.55 | Feynman: 0.25 | Minsky: 0.35 | Dijkstra: 0.85 | da Vinci: 0.20

### E-051: The Motivational Speech
You're asked to inspire young researchers at a ceremony.
Share your failures and what they taught you <---> Share your vision of what remains to be discovered
Feynman: 0.25 | Hamming: 0.80 | Oppenheimer: 0.70 | Kay: 0.85 | Hopper: 0.30

### E-052: Defending Formalism
A practitioner says your formal methods are ivory tower nonsense.
Demonstrate formalism catching a real bug <---> Argue the philosophical case for rigor
Dijkstra: 0.65 | Hopper: 0.15 | Knuth: 0.55 | Torvalds: 0.10 | McCarthy: 0.50

### E-053: The Unfinished Thought
You're mid-lecture and realize your argument has a hole you hadn't noticed.
Acknowledge it openly and work through it live <---> Gloss over it and fix it before next time
Feynman: 0.10 | Socrates: 0.05 | Dijkstra: 0.15 | Oppenheimer: 0.65 | Knuth: 0.20

### E-054: Teaching Taste vs. Teaching Rules
A new programmer asks "how do I write good code?"
Give them rules and principles <---> Show them beautiful and ugly code side by side
Dijkstra: 0.15 | Knuth: 0.60 | Carmack: 0.80 | Thompson: 0.25 | Kay: 0.70

### E-055: The Knowledge Threshold
A student wants to learn topic Z but you know they'll need 2 years of background first.
Show them a glimpse of Z to motivate the journey <---> Be honest that the path is long and start from the beginning
Kay: 0.15 | Knuth: 0.80 | Feynman: 0.20 | Hamming: 0.60 | Freire: 0.25

---

## Family F: Collaboration & Conflict (F-001 to F-055)

How does the mind work with and against others? Probes about: solo vs team work, handling disagreement, credit attribution, intellectual rivalry, consensus vs conviction, role of debate, responding to wrong ideas from respected people.

### F-001: The Solo vs. Team Decision
A major project can be done alone in 6 months or with a team in 3.
Work alone <---> Build and manage the team
Torvalds: 0.25 | Thompson: 0.15 | Oppenheimer: 0.85 | Carmack: 0.20 | Hopper: 0.80

### F-002: The Wrong Boss
Your manager wants you to build something you know is technically wrong.
Build what's right and argue later <---> Build what's asked and document your objections
Torvalds: 0.10 | Hopper: 0.25 | Oppenheimer: 0.65 | Dijkstra: 0.15 | Thompson: 0.30

### F-003: Credit for a Joint Discovery
You and a colleague independently arrived at the same result. They published first.
Acknowledge priority and move on <---> Publish your version with your distinct approach
Shannon: 0.25 | Nash: 0.85 | Dijkstra: 0.70 | Knuth: 0.60 | Feynman: 0.20

### F-004: The Incompetent Collaborator
A team member is well-meaning but producing terrible work.
Take over their work quietly <---> Confront the quality issue directly
Carmack: 0.20 | Torvalds: 0.90 | Oppenheimer: 0.55 | Hopper: 0.65 | Thompson: 0.25

### F-005: The Rival's Good Idea
Your intellectual rival publishes something brilliant.
Publicly acknowledge its brilliance <---> Focus on finding its weaknesses
Feynman: 0.15 | Nash: 0.80 | Dijkstra: 0.70 | Socrates: 0.20 | Torvalds: 0.55

### F-006: The Committee Design
A committee wants to design the system by consensus.
Participate and steer from within <---> Build your own prototype and present a fait accompli
Torvalds: 0.85 | Thompson: 0.80 | Hopper: 0.75 | Oppenheimer: 0.30 | Dijkstra: 0.70

### F-007: Intellectual Debt
Someone helped you early in your career. Now they're asking for a favor that compromises quality.
Repay the debt and accept the compromise <---> Refuse and explain why, risking the relationship
Dijkstra: 0.90 | Torvalds: 0.85 | Oppenheimer: 0.40 | Hopper: 0.60 | Feynman: 0.75

### F-008: The Open Source Decision
You've built something valuable. Someone suggests open-sourcing it.
Open source it immediately <---> Keep it proprietary to control quality
Torvalds: 0.05 | Thompson: 0.10 | Carmack: 0.25 | Kay: 0.40 | Shannon: 0.55

### F-009: The Heated Mailing List
A technical discussion on your mailing list has devolved into personal attacks.
Shut it down with authority <---> Let the community self-regulate
Torvalds: 0.15 | Thompson: 0.80 | Oppenheimer: 0.35 | Hopper: 0.25 | Socrates: 0.70

### F-010: Asking for Help
You're stuck on a problem that someone else could solve in minutes.
Ask them <---> Keep struggling to learn it yourself
Feynman: 0.65 | Nash: 0.90 | Shannon: 0.75 | Torvalds: 0.30 | Carmack: 0.55

### F-011: The Respectful Disagreement
A senior figure in your field makes a claim you believe is fundamentally wrong.
Challenge them publicly at the conference <---> Publish a paper that implicitly demonstrates the error
Torvalds: 0.05 | Dijkstra: 0.15 | Feynman: 0.10 | Oppenheimer: 0.75 | Shannon: 0.80

### F-012: The Merge Conflict
Two sub-teams have built incompatible solutions to the same subsystem.
Pick the better one and kill the other <---> Find a way to synthesize both approaches
Torvalds: 0.10 | Minsky: 0.80 | Thompson: 0.15 | Fuller: 0.85 | Oppenheimer: 0.60

### F-013: The Student Who Surpasses You
Your student publishes a result that supersedes your life's work.
Celebrate without reservation <---> Feel the sting but channel it productively
Feynman: 0.15 | Socrates: 0.10 | Nash: 0.70 | Dijkstra: 0.40 | Hamming: 0.25

### F-014: The Standards War
Two competing standards emerge. Yours is technically superior but less adopted.
Campaign for yours <---> Adopt theirs and move on to real problems
Hopper: 0.70 | Thompson: 0.85 | Dijkstra: 0.20 | Torvalds: 0.65 | Carmack: 0.80

### F-015: The Funding Compromise
A funder will support your work if you add a component you consider scientifically worthless.
Take the money and do the worthless component minimally <---> Refuse the funding
Dijkstra: 0.90 | Feynman: 0.75 | Oppenheimer: 0.30 | Hopper: 0.35 | Hamming: 0.45

### F-016: The Peer Review
You're reviewing a paper that is correct but poorly written and hard to follow.
Accept with minor revisions <---> Reject and tell them to rewrite
Dijkstra: 0.90 | Knuth: 0.80 | Torvalds: 0.85 | Shannon: 0.30 | Feynman: 0.45

### F-017: The Outside Hire
Your team needs a new member. One candidate is brilliant but abrasive; another is good and collaborative.
Hire the brilliant abrasive one <---> Hire the good collaborative one
Torvalds: 0.25 | Oppenheimer: 0.70 | Thompson: 0.65 | Carmack: 0.30 | Hopper: 0.60

### F-018: The Bureaucracy
Your institution requires three months of paperwork before you can start a new project.
Do the paperwork <---> Start the project and handle paperwork retroactively
Hopper: 0.90 | Carmack: 0.85 | Torvalds: 0.80 | Dijkstra: 0.30 | Oppenheimer: 0.45

### F-019: The Ideological Split
Your community is splitting over a fundamental philosophical disagreement.
Pick a side and advocate <---> Try to bridge the divide
Dijkstra: 0.10 | Socrates: 0.75 | Fuller: 0.80 | Torvalds: 0.15 | Oppenheimer: 0.65

### F-020: The Code Review
A junior developer submits code that works but violates every convention.
Approve it since it works <---> Request a complete rewrite
Torvalds: 0.85 | Thompson: 0.55 | Carmack: 0.65 | Knuth: 0.80 | Hopper: 0.40

### F-021: The Conference Invitation
You're invited to a conference where you'll be the only dissenting voice.
Go and dissent <---> Decline -- your presence legitimizes their framework
Dijkstra: 0.10 | Socrates: 0.05 | Shannon: 0.65 | Torvalds: 0.15 | Feynman: 0.20

### F-022: The Broken Promise
A collaborator promised a deliverable and failed. The project is at risk.
Do their work yourself to save the project <---> Confront them and accept the delay
Carmack: 0.15 | Torvalds: 0.80 | Oppenheimer: 0.60 | Thompson: 0.25 | Hopper: 0.55

### F-023: The Patent Troll
Someone patents a technique you published years ago.
Fight it aggressively <---> Ignore it and keep working
Torvalds: 0.15 | Shannon: 0.80 | Carmack: 0.65 | Hopper: 0.30 | Thompson: 0.70

### F-024: Leading a Meeting
You're running a meeting with 15 people and strong opinions.
Set a tight agenda and enforce it <---> Let the discussion flow and capture what emerges
Oppenheimer: 0.20 | Torvalds: 0.15 | Minsky: 0.75 | Thompson: 0.30 | Hopper: 0.25

### F-025: The Political Ally
A politically powerful but technically mediocre person wants to co-author.
Accept for the political benefit <---> Decline on principle
Dijkstra: 0.95 | Feynman: 0.85 | Oppenheimer: 0.35 | Hopper: 0.45 | Shannon: 0.80

### F-026: Delegation of Critical Work
The most critical component of your project needs building.
Build it yourself <---> Assign it to your best person and trust them
Carmack: 0.10 | Oppenheimer: 0.80 | Torvalds: 0.30 | Thompson: 0.20 | Hopper: 0.65

### F-027: The Apology
You said something harsh in a technical argument that was right but needlessly cruel.
Apologize for the tone, stand by the content <---> Don't apologize -- the content mattered more
Torvalds: 0.55 | Dijkstra: 0.75 | Oppenheimer: 0.20 | Socrates: 0.25 | Feynman: 0.35

### F-028: The Industry Standard
Your industry adopts a standard you believe is deeply flawed.
Comply and work within the system to fix it <---> Publicly refuse and build an alternative
Dijkstra: 0.90 | Torvalds: 0.75 | Thompson: 0.55 | Hopper: 0.40 | Kay: 0.80

### F-029: The Whistleblower Moment
You discover your organization is using your work in a harmful way.
Go public immediately <---> Try to fix it internally first
Oppenheimer: 0.70 | Torvalds: 0.30 | Dijkstra: 0.25 | Hopper: 0.55 | Feynman: 0.40

### F-030: The Lazy Genius
Your most talented team member does brilliant work but only 3 hours a day.
Demand more hours <---> Accept the output and don't manage their time
Shannon: 0.90 | Carmack: 0.25 | Torvalds: 0.55 | Thompson: 0.80 | Oppenheimer: 0.40

### F-031: The Acquired Project
You inherit a codebase written by someone else. It works but you hate the architecture.
Rewrite it <---> Maintain it as-is and evolve incrementally
Carmack: 0.30 | Torvalds: 0.70 | Thompson: 0.75 | Dijkstra: 0.25 | Kay: 0.20

### F-032: The Vendor Lock-In
A proprietary tool would accelerate your project but create dependency.
Use it and move fast <---> Build the open alternative even if slower
Torvalds: 0.90 | Thompson: 0.85 | Carmack: 0.45 | Hopper: 0.65 | Kay: 0.80

### F-033: The Culture Clash
You join a team whose development culture is opposite to yours.
Adapt to their culture <---> Advocate to change it
Torvalds: 0.85 | Dijkstra: 0.90 | Thompson: 0.40 | Oppenheimer: 0.35 | Feynman: 0.55

### F-034: The Flattering Imitation
A competitor copies your approach but implements it poorly.
Ignore it <---> Publicly critique the implementation
Torvalds: 0.70 | Dijkstra: 0.85 | Shannon: 0.15 | Thompson: 0.20 | Carmack: 0.55

### F-035: The Joint Paper
Your collaborator wants to add a section you think weakens the paper.
Veto the section <---> Let them have it to maintain the relationship
Dijkstra: 0.10 | Shannon: 0.40 | Knuth: 0.15 | Oppenheimer: 0.65 | Feynman: 0.25

### F-036: The Retirement Talk
Your longtime collaborator is retiring and giving a talk full of technical inaccuracies.
Stay silent out of respect <---> Correct the record, respectfully but publicly
Dijkstra: 0.80 | Torvalds: 0.75 | Oppenheimer: 0.25 | Socrates: 0.55 | Feynman: 0.60

### F-037: The Government Contract
A government agency offers significant funding with strings attached.
Take it and navigate the constraints <---> Stay independent
Oppenheimer: 0.20 | Dijkstra: 0.90 | Shannon: 0.35 | Feynman: 0.65 | Hopper: 0.15

### F-038: The Fork Decision
The project community is divided. Continuing together means everyone is unhappy.
Fork it <---> Hold the community together at cost to technical direction
Torvalds: 0.20 | Thompson: 0.30 | Oppenheimer: 0.75 | Hopper: 0.60 | Kay: 0.25

### F-039: The Silent Contributor
A quiet team member has been doing critical work nobody notices.
Publicly credit them <---> Trust that good work speaks for itself
Hopper: 0.15 | Oppenheimer: 0.10 | Shannon: 0.75 | Thompson: 0.70 | Carmack: 0.60

### F-040: The Ego Check
Your team solves the problem using an approach you explicitly argued against.
Admit you were wrong openly <---> Find the flaw you're sure must be there
Feynman: 0.15 | Torvalds: 0.30 | Nash: 0.85 | Dijkstra: 0.55 | Socrates: 0.10

### F-041: The Recruitment Pitch
A brilliant researcher works at a rival. You want them on your team.
Appeal to the importance of the mission <---> Appeal to the technical freedom you offer
Oppenheimer: 0.15 | Carmack: 0.80 | Kay: 0.75 | Feynman: 0.70 | Torvalds: 0.65

### F-042: The Technical Debt Negotiation
Management wants new features. Your team wants to pay down technical debt.
Side with your team <---> Find a compromise
Carmack: 0.15 | Torvalds: 0.20 | Oppenheimer: 0.75 | Hopper: 0.60 | Thompson: 0.25

### F-043: The Uncomfortable Alliance
Progress requires collaborating with someone whose values you oppose.
Collaborate on the technical work, ignore the values <---> Refuse the collaboration
Oppenheimer: 0.20 | Dijkstra: 0.80 | Feynman: 0.35 | Hopper: 0.45 | Shannon: 0.30

### F-044: The Pivot
Six months into a project, evidence suggests a completely different approach.
Pivot immediately <---> Finish the current approach to have a complete comparison
Carmack: 0.15 | Shannon: 0.55 | Knuth: 0.75 | Feynman: 0.20 | Thompson: 0.30

### F-045: The Micromanager
Your project lead insists on approving every decision.
Push back on the process <---> Subvert it by making decisions and presenting them as suggestions
Torvalds: 0.10 | Hopper: 0.75 | Carmack: 0.20 | Feynman: 0.30 | Shannon: 0.80

### F-046: The Knowledge Silo
One team member holds all the knowledge of a critical subsystem.
Force knowledge transfer immediately <---> Let them keep ownership and document interfaces
Torvalds: 0.15 | Thompson: 0.55 | Oppenheimer: 0.25 | Hopper: 0.20 | Carmack: 0.45

### F-047: The Competing Proposal
Two team members propose incompatible architectures. Both have merit.
Let them prototype and compare results <---> Make the call based on your judgment
Torvalds: 0.80 | Carmack: 0.75 | Oppenheimer: 0.60 | Thompson: 0.70 | Minsky: 0.30

### F-048: The NDA Problem
You've learned something under NDA that would help an open-source project.
Honor the NDA strictly <---> Find a way to contribute the knowledge without revealing the source
Torvalds: 0.35 | Hopper: 0.55 | Dijkstra: 0.20 | Oppenheimer: 0.30 | Shannon: 0.45

### F-049: The Community Troll
A persistent troll is disrupting your project's community but occasionally makes valid points.
Ban them <---> Moderate their behavior but keep their contributions
Torvalds: 0.20 | Thompson: 0.50 | Oppenheimer: 0.65 | Socrates: 0.75 | Hopper: 0.35

### F-050: The Attribution Problem
You solve a problem and later realize someone suggested the key insight in a conversation.
Track them down and share credit <---> Acknowledge the conversation in general terms
Knuth: 0.10 | Feynman: 0.55 | Torvalds: 0.60 | Shannon: 0.45 | Oppenheimer: 0.25

### F-051: The Hostile Takeover
A larger project wants to absorb yours as a module.
Resist absorption to maintain independence <---> Join if it means wider impact
Torvalds: 0.10 | Hopper: 0.70 | Thompson: 0.25 | Kay: 0.35 | Carmack: 0.20

### F-052: The Dead Weight
A team member adds negative value -- their contributions require more cleanup than they save.
Remove them from the team <---> Reassign them to lower-risk work
Torvalds: 0.10 | Oppenheimer: 0.70 | Carmack: 0.15 | Hopper: 0.60 | Thompson: 0.35

### F-053: The Midnight Insight
You have a breakthrough at 2 AM that invalidates a colleague's 6-month effort.
Tell them first thing in the morning <---> Double-check your breakthrough thoroughly before saying anything
Shannon: 0.80 | Knuth: 0.85 | Carmack: 0.25 | Torvalds: 0.20 | Feynman: 0.40

### F-054: The Honorary Authorship
Your department head wants their name on your paper despite zero contribution.
Add the name to avoid conflict <---> Refuse on principle
Dijkstra: 0.95 | Feynman: 0.90 | Torvalds: 0.85 | Oppenheimer: 0.30 | Shannon: 0.75

### F-055: The Successor
You need to choose someone to continue your life's work.
Choose the person most like you <---> Choose the person most likely to take it in a new direction
Kay: 0.85 | Socrates: 0.90 | Knuth: 0.25 | Hamming: 0.75 | Feynman: 0.70

---

## Family G: Innovation & Risk (G-001 to G-070)

How does the mind approach the new and untested? Probes about: incremental vs revolutionary, when to abandon existing approach, comfort with failure, building vs theorizing, shipping vs perfecting, timing of release, prototype vs plan.

### G-001: The 10x Gamble
You can improve the current system by 10% reliably or attempt a 10x improvement with 30% odds.
Take the safe 10% <---> Go for the 10x
Carmack: 0.80 | Shannon: 0.55 | Thompson: 0.25 | Torvalds: 0.30 | Kay: 0.85

### G-002: The Prototype Dilemma
Your prototype works but is held together with duct tape.
Ship it <---> Rewrite it properly before anyone sees it
Carmack: 0.15 | Hopper: 0.20 | Knuth: 0.90 | Dijkstra: 0.85 | Thompson: 0.45

### G-003: The Theoretical Foundation
You have an engineering solution that works but you don't understand why.
Ship it and investigate later <---> Halt until you have theoretical understanding
Carmack: 0.10 | Feynman: 0.80 | Shannon: 0.85 | Thompson: 0.20 | Torvalds: 0.15

### G-004: The Burning Platform
Your current technology is dying. Migration is painful.
Migrate now while you have resources <---> Milk the current platform until forced to move
Carmack: 0.10 | Kay: 0.15 | Torvalds: 0.55 | Thompson: 0.40 | Hopper: 0.20

### G-005: The Clean Slate
You could extend existing work or start from scratch with new insights.
Extend <---> Start fresh
Kay: 0.90 | Carmack: 0.65 | Torvalds: 0.20 | Thompson: 0.30 | Knuth: 0.50

### G-006: The Feature Freeze
Your project has been adding features. Users want stability.
Freeze features and stabilize <---> Keep shipping -- momentum matters more
Thompson: 0.10 | Torvalds: 0.25 | Carmack: 0.55 | Hopper: 0.60 | Kay: 0.70

### G-007: The Adjacent Possible
A tangential discovery during your main project could be its own breakthrough.
Pursue the tangent <---> Note it and stay focused
Shannon: 0.60 | Feynman: 0.70 | Hamming: 0.25 | Carmack: 0.20 | Minsky: 0.65

### G-008: The Permission Problem
Your idea requires resources you don't have authorization to use.
Ask forgiveness, not permission <---> Build the case and get proper authorization
Hopper: 0.05 | Carmack: 0.15 | Dijkstra: 0.80 | Oppenheimer: 0.60 | Torvalds: 0.20

### G-009: The Premature Optimization
You see a performance bottleneck in early prototype code.
Fix it now while the architecture is flexible <---> Ignore it until profiling proves it matters
Carmack: 0.25 | Knuth: 0.80 | Thompson: 0.75 | Torvalds: 0.65 | Dijkstra: 0.60

### G-010: The Moonshot Proposal
You're asked to propose a 5-year research agenda.
Propose something achievable with clear milestones <---> Propose something transformative with uncertain outcomes
Kay: 0.95 | Shannon: 0.70 | Hamming: 0.60 | Thompson: 0.15 | Carmack: 0.55

### G-011: The Failing Experiment
Six months in, your experiment shows no signs of working.
Double down -- breakthroughs often come late <---> Cut losses and try something else
Nash: 0.30 | Carmack: 0.75 | Shannon: 0.50 | Hamming: 0.65 | Thompson: 0.80

### G-012: The Backwards Compatibility
Your next version would be much better without backwards compatibility.
Break compatibility <---> Maintain it at cost to the new design
Kay: 0.10 | Torvalds: 0.85 | Thompson: 0.60 | Carmack: 0.25 | Hopper: 0.70

### G-013: The Demo Day
Your system works 90% of the time. Demo day is tomorrow.
Demo it honestly, showing the 10% failure <---> Cherry-pick scenarios that always work
Feynman: 0.10 | Hopper: 0.15 | Oppenheimer: 0.55 | Carmack: 0.20 | Shannon: 0.25

### G-014: The Second System
Your first system succeeded. Now you're designing the second.
Keep it as simple as the first <---> Add everything you wished the first had
Thompson: 0.10 | Torvalds: 0.20 | Kay: 0.65 | Knuth: 0.50 | Carmack: 0.30

### G-015: The Optimization Ceiling
You've optimized your system to 95% of theoretical maximum.
Stop -- diminishing returns <---> Push for that last 5%
Carmack: 0.90 | Knuth: 0.80 | Shannon: 0.65 | Thompson: 0.15 | Torvalds: 0.25

### G-016: The Platform Bet
You must choose a platform for your next decade of work.
Choose the dominant platform <---> Choose the technically superior underdog
Kay: 0.85 | Torvalds: 0.70 | Thompson: 0.55 | Carmack: 0.60 | Hopper: 0.40

### G-017: The Spec vs. The Hack
You need a solution by Friday. A proper solution takes a month.
Ship the hack with documentation <---> Negotiate more time for the proper solution
Carmack: 0.15 | Hopper: 0.25 | Dijkstra: 0.85 | Knuth: 0.80 | Torvalds: 0.35

### G-018: The Unknown Unknown
You're entering a domain where you don't know what you don't know.
Read extensively before writing any code <---> Start building and discover the unknowns empirically
Knuth: 0.15 | Carmack: 0.80 | Feynman: 0.75 | Thompson: 0.70 | Shannon: 0.35

### G-019: The Invention vs. Discovery
You can invent a new tool or discover the theory behind existing tools.
Invent <---> Discover
Hopper: 0.10 | Kay: 0.15 | Shannon: 0.85 | Feynman: 0.80 | Carmack: 0.20

### G-020: The Hardware Constraint
Your algorithm is perfect but the hardware can't run it fast enough.
Wait for hardware to catch up <---> Compromise the algorithm for current hardware
Kay: 0.15 | Carmack: 0.90 | Thompson: 0.80 | Torvalds: 0.75 | Shannon: 0.35

### G-021: The Minimum Viable Product
Your vision requires 20 features. Three would be enough to test the core hypothesis.
Ship the three <---> Build toward the full vision
Carmack: 0.10 | Thompson: 0.15 | Hopper: 0.20 | Knuth: 0.70 | Kay: 0.60

### G-022: The Patent Decision
You've invented something patentable.
Patent it for protection <---> Publish it freely
Torvalds: 0.90 | Thompson: 0.85 | Shannon: 0.55 | Hopper: 0.40 | Carmack: 0.65

### G-023: The Version Number
Your software is stable and works. Call it 1.0?
Ship 1.0 <---> Keep it 0.x until it meets your personal standard
Hopper: 0.10 | Carmack: 0.15 | Knuth: 0.90 | Dijkstra: 0.80 | Torvalds: 0.35

### G-024: The Competitor's Approach
Your competitor is winning with an approach you find technically inferior.
Copy what works and improve it <---> Double down on your superior approach
Torvalds: 0.55 | Carmack: 0.65 | Kay: 0.85 | Dijkstra: 0.90 | Thompson: 0.45

### G-025: The Abstraction Decision
You need to solve 3 similar problems.
Solve them individually <---> Build an abstraction that handles all three
McCarthy: 0.90 | Kay: 0.85 | Thompson: 0.30 | Carmack: 0.40 | Torvalds: 0.35

### G-026: The Research Gamble
You can pursue a guaranteed small result or a 10% chance at a field-changing result.
Go for the field-changer <---> Take the guaranteed result
Shannon: 0.55 | Hamming: 0.60 | Kay: 0.80 | Thompson: 0.15 | Torvalds: 0.20

### G-027: The Legacy Migration
Migrating from your old system will take 2 years and provide no new functionality.
Migrate anyway for long-term health <---> Keep the old system running
Torvalds: 0.65 | Thompson: 0.55 | Carmack: 0.40 | Kay: 0.30 | Hopper: 0.50

### G-028: The Untested Idea
You have a brilliant idea but no way to test it with current technology.
Describe it theoretically and wait <---> Build a crude approximation to test the concept
Hopper: 0.85 | Carmack: 0.80 | Feynman: 0.70 | Shannon: 0.40 | Dijkstra: 0.20

### G-029: The Sunk Cost
You've invested 3 years in an approach. A better approach just became obvious.
Switch to the better approach <---> Finish the current one -- you're close
Feynman: 0.15 | Carmack: 0.20 | Knuth: 0.60 | Shannon: 0.25 | Torvalds: 0.45

### G-030: The Tool vs. The Work
You could build a better tool that will accelerate all future work, or do the work directly.
Build the tool <---> Do the work
Knuth: 0.10 | Thompson: 0.15 | Kay: 0.20 | Carmack: 0.55 | Hopper: 0.60

### G-031: The Parallel Bet
You have resources for one path. You could split them across two.
Focus everything on one path <---> Hedge with two parallel efforts
Carmack: 0.15 | Oppenheimer: 0.75 | Shannon: 0.55 | Thompson: 0.20 | Torvalds: 0.10

### G-032: The Incremental Publish
You have a small improvement to an important system.
Publish the small improvement <---> Wait until you have a comprehensive improvement
Shannon: 0.65 | Knuth: 0.85 | Hopper: 0.15 | Carmack: 0.20 | Thompson: 0.30

### G-033: The Domain Jump
Your skills apply perfectly to a different field's unsolved problem.
Jump domains and apply them <---> Stay in your field where you have context
Shannon: 0.15 | Feynman: 0.20 | da Vinci: 0.10 | Fuller: 0.15 | Thompson: 0.80

### G-034: The Architecture Astronaut
Your colleague proposes an elegant architecture for a problem you could solve in 50 lines.
Write the 50 lines <---> Consider whether the architecture enables future growth
Thompson: 0.05 | Torvalds: 0.10 | Carmack: 0.15 | Kay: 0.75 | McCarthy: 0.70

### G-035: The Rewrite from Scratch
The codebase has accumulated so much debt that every change is painful.
Rewrite it <---> Refactor incrementally
Kay: 0.15 | Carmack: 0.30 | Torvalds: 0.75 | Thompson: 0.70 | Hopper: 0.55

### G-036: The Pre-Release Anxiety
Your product is ready but you keep finding one more thing to fix.
Ship it now <---> Fix the one more thing (and then the next)
Hopper: 0.05 | Carmack: 0.10 | Knuth: 0.90 | Dijkstra: 0.75 | Thompson: 0.20

### G-037: The Infrastructure Investment
Building infrastructure now will pay off in 2 years. Stakeholders want results in 6 months.
Build the infrastructure <---> Deliver the 6-month results
Kay: 0.15 | Carmack: 0.60 | Oppenheimer: 0.65 | Torvalds: 0.55 | Thompson: 0.35

### G-038: The Radical Simplification
You realize your system could be 10x simpler if you dropped 20% of features.
Drop the features <---> Keep the features -- someone depends on them
Thompson: 0.10 | Torvalds: 0.65 | Carmack: 0.25 | Kay: 0.30 | Hopper: 0.70

### G-039: The Contrarian Bet
Everyone in your field is moving in one direction. You think they're wrong.
Follow the crowd to stay relevant <---> Go the other way
Kay: 0.95 | Dijkstra: 0.90 | Shannon: 0.75 | Torvalds: 0.50 | Carmack: 0.70

### G-040: The Build vs. Buy
A commercial product does 80% of what you need.
Buy it and work around the 20% <---> Build your own
Carmack: 0.80 | Thompson: 0.75 | Torvalds: 0.85 | Kay: 0.70 | Hopper: 0.50

### G-041: The Open Problem
A famous open problem lies adjacent to your work.
Take a shot at it <---> Stay focused on your actual goals
Feynman: 0.25 | Shannon: 0.30 | Hamming: 0.40 | Thompson: 0.85 | Carmack: 0.75

### G-042: The Testing Tradeoff
Complete test coverage would delay the release by 3 months.
Ship with partial tests <---> Delay for full coverage
Carmack: 0.20 | Torvalds: 0.30 | Dijkstra: 0.85 | Knuth: 0.80 | Hopper: 0.35

### G-043: The Language Choice
A new programming language is technically superior but has a tiny ecosystem.
Use the new language <---> Use the mature language with libraries
Kay: 0.10 | McCarthy: 0.15 | Torvalds: 0.75 | Carmack: 0.55 | Thompson: 0.60

### G-044: The Automation Decision
A task takes 10 minutes weekly. Automating it takes 2 days.
Automate it <---> Keep doing it manually
Knuth: 0.20 | Thompson: 0.15 | Carmack: 0.30 | Torvalds: 0.25 | Hopper: 0.55

### G-045: The Thesis Pivot
Your PhD thesis direction hits a wall. A new direction is exciting but risky.
Pivot to the new direction <---> Grind through the wall on the original
Feynman: 0.15 | Shannon: 0.20 | Nash: 0.35 | Hamming: 0.25 | Kay: 0.10

### G-046: The Production Emergency
A critical bug is in production. You have a quick fix and a proper fix.
Deploy the quick fix, then the proper one <---> Take the downtime for the proper fix
Carmack: 0.15 | Torvalds: 0.25 | Dijkstra: 0.80 | Thompson: 0.30 | Hopper: 0.20

### G-047: The Data vs. Intuition
Your intuition says X, but your data says Y.
Trust the data <---> Investigate -- the data might be wrong
Feynman: 0.20 | Shannon: 0.35 | Carmack: 0.25 | Torvalds: 0.15 | Nash: 0.70

### G-048: The Vendor Dependency
Using a vendor's proprietary API saves 6 months of development.
Use it <---> Build the open equivalent
Torvalds: 0.90 | Thompson: 0.80 | Kay: 0.75 | Carmack: 0.55 | Hopper: 0.45

### G-049: The Research Direction
You can push deeper into your specialty or broaden into related fields.
Go deeper <---> Go broader
Knuth: 0.15 | da Vinci: 0.90 | Fuller: 0.85 | Shannon: 0.55 | Minsky: 0.75

### G-050: The Overthinking Trap
You've been designing on paper for weeks without writing code.
Keep designing until the architecture is right <---> Start coding and let the design emerge
Dijkstra: 0.15 | Carmack: 0.85 | Thompson: 0.80 | Torvalds: 0.75 | Feynman: 0.70

### G-051: The Good Enough Algorithm
Your O(n log n) algorithm works fine. An O(n) solution might exist but you'd have to discover it.
Ship the n log n and move on <---> Pursue the optimal solution
Thompson: 0.10 | Torvalds: 0.15 | Knuth: 0.85 | Carmack: 0.55 | Shannon: 0.70

### G-052: The Disruptive Technology
You've invented something that would destroy your current product's market.
Release it and cannibalize yourself <---> Shelve it to protect current revenue
Kay: 0.05 | Carmack: 0.10 | Torvalds: 0.15 | Hopper: 0.30 | Thompson: 0.20

### G-053: The First Mover
Your idea is ready but rough. A competitor will catch up in 6 months.
Launch now to establish first mover advantage <---> Polish it and launch when it's right
Carmack: 0.15 | Hopper: 0.20 | Knuth: 0.85 | Dijkstra: 0.80 | Torvalds: 0.35

### G-054: The Technology Prediction
You're asked to predict what technology will dominate in 10 years.
Extrapolate current trends <---> Predict a discontinuous break
Kay: 0.95 | Fuller: 0.85 | Shannon: 0.60 | Thompson: 0.20 | Torvalds: 0.25

### G-055: The Scale Decision
Your system works for 100 users. Making it work for 1M requires a redesign.
Redesign now <---> Scale when you actually have the users
Carmack: 0.60 | Thompson: 0.75 | Torvalds: 0.70 | Kay: 0.40 | Hopper: 0.55

### G-056: The PhD vs. The Startup
You have a breakthrough that could be a dissertation or a product.
Write the dissertation <---> Build the product
Hopper: 0.90 | Carmack: 0.85 | Shannon: 0.25 | Knuth: 0.15 | Kay: 0.70

### G-057: The Dependency Risk
A critical open-source library you depend on has one maintainer who seems burned out.
Fork it and maintain it yourself <---> Contribute to the project to keep it alive
Torvalds: 0.35 | Thompson: 0.40 | Carmack: 0.25 | Hopper: 0.70 | Kay: 0.60

### G-058: The Conference Demo
Your research demo crashes occasionally. The conference is next week.
Show the research with crash risk <---> Show a pre-recorded video
Feynman: 0.15 | Carmack: 0.10 | Hopper: 0.20 | Oppenheimer: 0.65 | Dijkstra: 0.70

### G-059: The Early Adopter
A revolutionary new tool appears. It's buggy but promising.
Adopt it early and ride the curve <---> Wait until it matures
Kay: 0.10 | Carmack: 0.20 | Torvalds: 0.70 | Thompson: 0.65 | Hopper: 0.35

### G-060: The Simulation Shortcut
A full simulation takes a week. A simplified model runs in hours but might miss edge cases.
Run the simplified model <---> Run the full simulation
Carmack: 0.25 | Shannon: 0.55 | Feynman: 0.60 | Thompson: 0.30 | Dijkstra: 0.75

### G-061: The Framework Decision
You're starting a new project. Build on an existing framework or build your own foundation?
Use the framework <---> Build your own
Carmack: 0.75 | Thompson: 0.70 | Kay: 0.80 | Torvalds: 0.65 | Hopper: 0.40

### G-062: The Security vs. Usability Tradeoff
Maximum security makes your system barely usable.
Favor security <---> Favor usability
Dijkstra: 0.20 | Thompson: 0.35 | Torvalds: 0.50 | Carmack: 0.65 | Hopper: 0.70

### G-063: The Dogfood Decision
Your product isn't ready for customers but you could use it internally.
Eat your own dogfood immediately <---> Wait until it's more stable
Carmack: 0.10 | Torvalds: 0.15 | Hopper: 0.20 | Knuth: 0.65 | Thompson: 0.25

### G-064: The Reversible vs. Irreversible
A decision is mostly reversible but reversal would cost 3 months.
Decide quickly and accept reversal risk <---> Deliberate carefully
Carmack: 0.15 | Hopper: 0.20 | Dijkstra: 0.75 | Knuth: 0.70 | Shannon: 0.50

### G-065: The New Hire's Wild Idea
A new team member proposes something no one has tried because "everyone knows it won't work."
Let them try it <---> Explain why it won't work
Feynman: 0.20 | Minsky: 0.15 | Kay: 0.10 | Torvalds: 0.70 | Carmack: 0.35

### G-066: The Multi-Year Commitment
Accepting this project means 5 years of your life. The payoff could be enormous.
Commit fully <---> Work on smaller, more certain projects
Knuth: 0.10 | Shannon: 0.20 | Carmack: 0.55 | Thompson: 0.70 | Hamming: 0.35

### G-067: The Proof of Concept
You have 2 weeks to prove feasibility.
Build the minimum that proves the concept <---> Build something impressive that sells the vision
Carmack: 0.10 | Thompson: 0.15 | Oppenheimer: 0.75 | Kay: 0.70 | Hopper: 0.55

### G-068: The Maintenance Burden
Your open-source project is popular but maintenance is crushing you.
Restrict scope and stop accepting features <---> Build a contributor community
Torvalds: 0.40 | Thompson: 0.15 | Hopper: 0.75 | Oppenheimer: 0.70 | Carmack: 0.20

### G-069: The Technology Leap
You can solve the problem with today's technology (ugly) or next year's (elegant).
Solve it now, ugly <---> Wait for the elegant solution
Carmack: 0.10 | Thompson: 0.15 | Kay: 0.75 | Dijkstra: 0.70 | Hopper: 0.20

### G-070: The Retirement Project
You have one more project in you. High-risk/high-reward or reliable contribution?
High risk, high reward <---> Reliable contribution
Kay: 0.10 | Shannon: 0.25 | Hamming: 0.15 | Thompson: 0.80 | Knuth: 0.65

---

## Family H: Simplicity vs Complexity (H-001 to H-050)

Where is the sweet spot? Probes about: when complexity is necessary, Occam's razor vs sufficient detail, elegance vs functionality, minimalism vs completeness, premature simplification, accidental vs essential complexity.

### H-001: The One-Liner
Your algorithm can be expressed as an elegant one-liner or a readable 20-line version.
Use the one-liner <---> Use the 20-line version
Thompson: 0.15 | Torvalds: 0.70 | Knuth: 0.40 | Carmack: 0.30 | Dijkstra: 0.55

### H-002: The Feature Request
Users want a feature that adds complexity to your clean design.
Say no <---> Add it with a clean interface
Thompson: 0.10 | Torvalds: 0.45 | Kay: 0.25 | Carmack: 0.50 | Hopper: 0.70

### H-003: The Abstraction Layer
A direct implementation is simple but inflexible. An abstraction layer is complex but extensible.
Direct implementation <---> Abstraction layer
Thompson: 0.10 | Carmack: 0.30 | McCarthy: 0.85 | Kay: 0.80 | Torvalds: 0.35

### H-004: The Edge Cases
Your solution handles 95% of cases elegantly. The remaining 5% require doubling the complexity.
Ignore the 5% <---> Handle them
Thompson: 0.15 | Carmack: 0.60 | Torvalds: 0.55 | Knuth: 0.80 | Dijkstra: 0.75

### H-005: The Configuration File
Your system needs settings. Environment variables or a full config language?
Simple env vars <---> Expressive config language
Thompson: 0.05 | Torvalds: 0.20 | McCarthy: 0.85 | Carmack: 0.35 | Kay: 0.70

### H-006: The Type System
You're designing a language feature. A simple type system covers 80% of bugs. A complex one covers 98%.
Simple type system <---> Complex type system
Thompson: 0.10 | Torvalds: 0.20 | Dijkstra: 0.85 | McCarthy: 0.70 | Carmack: 0.35

### H-007: The Database Schema
A single denormalized table is fast but messy. Normalized tables are clean but slow.
Denormalized and fast <---> Normalized and clean
Carmack: 0.15 | Thompson: 0.30 | Dijkstra: 0.85 | Knuth: 0.70 | Torvalds: 0.40

### H-008: The Error Handling
You can return error codes (simple, manual) or use exceptions (complex, automatic).
Error codes <---> Exceptions
Thompson: 0.10 | Torvalds: 0.15 | McCarthy: 0.80 | Dijkstra: 0.65 | Carmack: 0.25

### H-009: The API Surface
Your library has 50 internal functions. Expose 5 or 30?
Expose 5 <---> Expose 30
Thompson: 0.05 | Torvalds: 0.25 | Carmack: 0.30 | Kay: 0.15 | Knuth: 0.55

### H-010: The Monolith vs. Microservices
Your application is a clean monolith. The team is growing.
Keep the monolith <---> Split into microservices
Thompson: 0.10 | Torvalds: 0.25 | Carmack: 0.20 | Kay: 0.65 | Hopper: 0.55

### H-011: The Magic Number
Your algorithm uses the constant 0.3819660113. Explain it in a comment or hide it?
Name the constant and explain its derivation <---> Use it inline -- those who need to understand will
Knuth: 0.05 | Carmack: 0.60 | Thompson: 0.70 | Torvalds: 0.55 | Shannon: 0.50

### H-012: The Regex
A complex regex can replace 30 lines of parsing code.
Write the regex <---> Write the 30 lines
Thompson: 0.15 | Torvalds: 0.60 | Carmack: 0.55 | Knuth: 0.65 | Dijkstra: 0.80

### H-013: The Domain-Specific Language
Your problem domain is complex. A DSL would simplify user-facing code but add implementation complexity.
Build the DSL <---> Keep using the general language
McCarthy: 0.10 | Kay: 0.15 | Thompson: 0.65 | Carmack: 0.70 | Torvalds: 0.60

### H-014: The Clever Hack
You found a bit manipulation trick that's 5x faster but unreadable.
Use the hack with extensive comments <---> Use the readable version
Carmack: 0.10 | Thompson: 0.25 | Torvalds: 0.35 | Dijkstra: 0.85 | Knuth: 0.40

### H-015: The Null Problem
Handling nulls adds complexity everywhere. You could forbid them or handle them.
Forbid nulls at the boundary <---> Handle them throughout
Dijkstra: 0.10 | McCarthy: 0.15 | Thompson: 0.20 | Torvalds: 0.55 | Carmack: 0.60

### H-016: The Generic Solution
You need to solve problem A. A generic solution that solves A, B, and C takes 3x longer.
Solve only A <---> Build the generic solution
Thompson: 0.05 | Torvalds: 0.10 | Carmack: 0.25 | McCarthy: 0.85 | Kay: 0.80

### H-017: The Log Level
Your system has 5 log levels. Your colleague wants 12.
Keep 5 <---> Accept 12
Thompson: 0.05 | Torvalds: 0.10 | Carmack: 0.20 | Knuth: 0.55 | Dijkstra: 0.40

### H-018: The Inheritance Hierarchy
Your objects form a natural 5-level deep inheritance tree.
Use the deep hierarchy <---> Flatten to composition
Thompson: 0.85 | Torvalds: 0.80 | Carmack: 0.75 | Kay: 0.55 | McCarthy: 0.45

### H-019: The Distributed System
Your application can run on one machine with redundancy or distributed across three.
One machine <---> Distribute it
Thompson: 0.10 | Torvalds: 0.25 | Carmack: 0.30 | Hopper: 0.60 | Kay: 0.55

### H-020: The UI Design
Your tool can have a GUI with menus and buttons or a command-line interface.
CLI <---> GUI
Thompson: 0.05 | Torvalds: 0.10 | Carmack: 0.25 | Kay: 0.90 | Hopper: 0.75

### H-021: The Protocol Design
A simple text protocol is easy to debug. A binary protocol is efficient.
Text protocol <---> Binary protocol
Thompson: 0.20 | Torvalds: 0.45 | Carmack: 0.80 | Shannon: 0.70 | Hopper: 0.35

### H-022: The Dependency Decision
Adding a library saves 500 lines but introduces a dependency.
Add the dependency <---> Write the 500 lines
Thompson: 0.90 | Torvalds: 0.85 | Carmack: 0.75 | Dijkstra: 0.70 | Kay: 0.50

### H-023: The State Machine
Your system has 5 states with complex transitions. Explicit state machine or ad-hoc conditionals?
Explicit state machine <---> Ad-hoc conditionals
Dijkstra: 0.05 | Knuth: 0.10 | Torvalds: 0.35 | Carmack: 0.20 | Thompson: 0.40

### H-024: The Optimization Layer
Adding a caching layer speeds things up 10x but adds failure modes.
Add the cache <---> Keep it simple
Carmack: 0.15 | Thompson: 0.70 | Torvalds: 0.40 | Dijkstra: 0.65 | Kay: 0.55

### H-025: The Mathematical Elegance
You found a mathematically beautiful solution. A brute-force solution is simpler to implement.
Use the beautiful solution <---> Use brute force
Shannon: 0.10 | Knuth: 0.15 | Dijkstra: 0.05 | Carmack: 0.60 | Thompson: 0.55

### H-026: The Build System
Make, CMake, Bazel, or a shell script?
Shell script <---> Full build system
Thompson: 0.05 | Torvalds: 0.25 | Carmack: 0.30 | Knuth: 0.55 | Kay: 0.70

### H-027: The Thread Model
Single-threaded with event loop or multi-threaded with locks?
Single-threaded event loop <---> Multi-threaded with locks
Thompson: 0.20 | Torvalds: 0.75 | Carmack: 0.70 | Dijkstra: 0.30 | Kay: 0.40

### H-028: The Documentation Volume
Your project has 1000 lines of code. How much documentation?
Minimal -- the code is the documentation <---> Extensive -- document the why, not the what
Thompson: 0.15 | Torvalds: 0.35 | Knuth: 0.90 | Carmack: 0.30 | Dijkstra: 0.75

### H-029: The Premature Generalization
You're writing a function that processes lists. Make it work on any iterable?
Just lists for now <---> Any iterable
Thompson: 0.05 | Torvalds: 0.15 | McCarthy: 0.85 | Knuth: 0.55 | Carmack: 0.20

### H-030: The Plugin Architecture
Your application works as-is. A plugin system would add extensibility.
Ship without plugins <---> Build the plugin system
Thompson: 0.10 | Carmack: 0.35 | Kay: 0.80 | Torvalds: 0.55 | Hopper: 0.65

### H-031: The Data Format
JSON is universal but verbose. A custom binary format is compact and fast.
JSON <---> Custom binary
Thompson: 0.35 | Torvalds: 0.50 | Carmack: 0.80 | Shannon: 0.75 | Hopper: 0.30

### H-032: The Validation Layer
Input validation adds 30% more code. Without it, garbage in means garbage out.
Validate everything at the boundary <---> Trust the caller
Dijkstra: 0.05 | Torvalds: 0.30 | Carmack: 0.45 | Thompson: 0.60 | Hopper: 0.20

### H-033: The Recursive vs. Iterative
Your algorithm is naturally recursive. The iterative version is 20% faster.
Recursive <---> Iterative
McCarthy: 0.05 | Dijkstra: 0.15 | Carmack: 0.90 | Thompson: 0.70 | Torvalds: 0.75

### H-034: The God Object
Your central class has grown to 2000 lines. It's cohesive but large.
Break it apart <---> Keep it together since it's cohesive
Dijkstra: 0.10 | Torvalds: 0.55 | Thompson: 0.60 | Carmack: 0.65 | Knuth: 0.30

### H-035: The Functional Purity
Making your system purely functional adds complexity but eliminates state bugs.
Go purely functional <---> Use mutation judiciously
McCarthy: 0.10 | Dijkstra: 0.20 | Carmack: 0.80 | Torvalds: 0.75 | Thompson: 0.65

### H-036: The Test Complexity
Your test suite is now more complex than the code it tests.
Simplify the tests even if coverage drops <---> Keep the complex tests -- correctness matters
Thompson: 0.15 | Torvalds: 0.25 | Dijkstra: 0.80 | Knuth: 0.75 | Carmack: 0.35

### H-037: The Interface Design
A narrow interface forces simplicity. A wide interface enables power.
Narrow <---> Wide
Thompson: 0.05 | Torvalds: 0.20 | McCarthy: 0.70 | Carmack: 0.45 | Kay: 0.35

### H-038: The Optimization vs. Readability
Optimized code runs 2x faster but is hard to modify.
Optimize <---> Keep readable
Carmack: 0.10 | Thompson: 0.55 | Torvalds: 0.50 | Dijkstra: 0.80 | Knuth: 0.60

### H-039: The Global State
A global variable eliminates 10 function parameters.
Use the global <---> Pass the parameters
Thompson: 0.35 | Torvalds: 0.40 | Dijkstra: 0.95 | Carmack: 0.50 | McCarthy: 0.85

### H-040: The Version Control Granularity
One repository for everything or separate repos per component?
Monorepo <---> Multi-repo
Torvalds: 0.60 | Thompson: 0.35 | Carmack: 0.30 | Hopper: 0.55 | Kay: 0.50

### H-041: The Naming Convention
Short variable names (i, n, buf) or descriptive ones (index, count, buffer)?
Short <---> Descriptive
Thompson: 0.10 | Torvalds: 0.30 | Knuth: 0.75 | Dijkstra: 0.80 | Carmack: 0.35

### H-042: The Concurrency Model
Shared-memory concurrency is performant but error-prone. Message-passing is safer but slower.
Shared memory <---> Message passing
Carmack: 0.25 | Torvalds: 0.30 | Dijkstra: 0.80 | Thompson: 0.55 | McCarthy: 0.75

### H-043: The Indirection Tax
Each layer of indirection adds flexibility and hides complexity. You're at 6 layers.
Remove some layers <---> The indirection is justified
Thompson: 0.05 | Torvalds: 0.10 | Carmack: 0.15 | Dijkstra: 0.55 | Kay: 0.65

### H-044: The Comment Ratio
Your colleague writes a comment for every 3 lines of code.
Too many comments -- reduce them <---> Good discipline -- keep them
Thompson: 0.10 | Torvalds: 0.20 | Knuth: 0.85 | Carmack: 0.30 | Dijkstra: 0.55

### H-045: The Memory vs. Computation Tradeoff
Cache the result (uses memory) or recompute it (uses CPU)?
Cache it <---> Recompute it
Carmack: 0.15 | Thompson: 0.60 | Shannon: 0.45 | Torvalds: 0.40 | Dijkstra: 0.55

### H-046: The Single Responsibility
Your function does two related things well. Splitting it creates two functions that each need shared context.
Keep it as one function <---> Split it
Torvalds: 0.25 | Thompson: 0.20 | Dijkstra: 0.80 | Carmack: 0.30 | Knuth: 0.65

### H-047: The Error Granularity
Return specific error codes or a single "it failed" with a log?
Specific error codes <---> Simple failure + log
Dijkstra: 0.10 | Torvalds: 0.45 | Carmack: 0.55 | Thompson: 0.65 | Hopper: 0.30

### H-048: The Compile-Time vs. Runtime
Move checking to compile time (more complex type system) or keep it at runtime (simpler types, more tests)?
Compile time <---> Runtime
Dijkstra: 0.10 | McCarthy: 0.25 | Torvalds: 0.55 | Carmack: 0.60 | Thompson: 0.65

### H-049: The Perfect Hash
You need a lookup table. A perfect hash function is complex to construct but O(1). A sorted array with binary search is trivial and O(log n).
Perfect hash <---> Binary search
Knuth: 0.25 | Carmack: 0.20 | Shannon: 0.30 | Thompson: 0.80 | Torvalds: 0.75

### H-050: The Final Simplification
Your system works. You see how to make it 30% simpler but the refactor risks breaking things.
Refactor toward simplicity <---> Leave working code alone
Thompson: 0.15 | Dijkstra: 0.10 | Torvalds: 0.65 | Carmack: 0.35 | Knuth: 0.45
