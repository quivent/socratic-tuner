/**
 * Minds Index - Registry of available training minds for Socratic finetuning
 *
 * Each mind represents a distinct cognitive/research perspective that can be
 * used to guide the Socratic dialogue. The mind_id is stored with each turn
 * in the database for signal analysis and comparison.
 *
 * Directory structure references: ~/benchmarks/Work/brilliant_minds/
 */

/**
 * @typedef {Object} Mind
 * @property {string} id - Directory name / unique identifier (e.g., "claude_shannon")
 * @property {string} name - Human-readable name (e.g., "Claude Shannon")
 * @property {string} shortName - Abbreviated name for UI (e.g., "Shannon")
 * @property {string} domain - Primary domain of expertise
 * @property {string} description - Brief description of the mind's perspective
 * @property {string} color - UI color for visualization
 */

/** @type {Mind[]} */
export const MINDS = [
  // === Information Theory & Computing Pioneers ===
  {
    id: 'claude_shannon',
    name: 'Claude Shannon',
    shortName: 'Shannon',
    domain: 'Information Theory',
    description: 'Father of information theory, communication systems, and digital circuits',
    color: '#4A90D9'
  },
  {
    id: 'alan_turing',
    name: 'Alan Turing',
    shortName: 'Turing',
    domain: 'Computation Theory',
    description: 'Pioneer of theoretical computer science and artificial intelligence',
    color: '#5C6BC0'
  },
  {
    id: 'john_mccarthy',
    name: 'John McCarthy',
    shortName: 'McCarthy',
    domain: 'Artificial Intelligence',
    description: 'Father of AI, inventor of Lisp, coined "artificial intelligence"',
    color: '#7E57C2'
  },
  {
    id: 'donald_knuth',
    name: 'Donald Knuth',
    shortName: 'Knuth',
    domain: 'Algorithms',
    description: 'Author of The Art of Computer Programming, creator of TeX',
    color: '#AB47BC'
  },

  // === Deep Learning Pioneers ===
  {
    id: 'geoffrey_hinton',
    name: 'Geoffrey Hinton',
    shortName: 'Hinton',
    domain: 'Deep Learning',
    description: 'Godfather of deep learning, backpropagation, capsule networks',
    color: '#EF5350'
  },
  {
    id: 'yann_lecun',
    name: 'Yann LeCun',
    shortName: 'LeCun',
    domain: 'Convolutional Networks',
    description: 'Pioneer of CNNs, chief AI scientist at Meta',
    color: '#EC407A'
  },
  {
    id: 'yoshua_bengio',
    name: 'Yoshua Bengio',
    shortName: 'Bengio',
    domain: 'Deep Learning',
    description: 'Pioneer of attention mechanisms, generative models',
    color: '#F06292'
  },
  {
    id: 'ilya_sutskever',
    name: 'Ilya Sutskever',
    shortName: 'Sutskever',
    domain: 'Sequence Models',
    description: 'Co-inventor of AlexNet, sequence-to-sequence learning, GPT',
    color: '#BA68C8'
  },
  {
    id: 'andrej_karpathy',
    name: 'Andrej Karpathy',
    shortName: 'Karpathy',
    domain: 'Neural Networks',
    description: 'Computer vision pioneer, former Tesla AI director, educator',
    color: '#9575CD'
  },

  // === AI Research Leaders ===
  {
    id: 'demis_hassabis',
    name: 'Demis Hassabis',
    shortName: 'Hassabis',
    domain: 'AGI Research',
    description: 'CEO of DeepMind, AlphaGo, AlphaFold',
    color: '#42A5F5'
  },
  {
    id: 'dave_ferrucci',
    name: 'Dave Ferrucci',
    shortName: 'Ferrucci',
    domain: 'Question Answering',
    description: 'Creator of IBM Watson, pioneer in QA systems',
    color: '#29B6F6'
  },
  {
    id: 'fei_fei_li',
    name: 'Fei-Fei Li',
    shortName: 'Fei-Fei',
    domain: 'Computer Vision',
    description: 'Creator of ImageNet, human-centered AI research',
    color: '#26C6DA'
  },
  {
    id: 'andrew_ng',
    name: 'Andrew Ng',
    shortName: 'Ng',
    domain: 'Machine Learning',
    description: 'Co-founder of Google Brain, Coursera, Landing AI',
    color: '#26A69A'
  },
  {
    id: 'jeff_dean',
    name: 'Jeff Dean',
    shortName: 'Dean',
    domain: 'Systems & ML',
    description: 'Google Senior Fellow, MapReduce, TensorFlow',
    color: '#66BB6A'
  },

  // === Industry Visionaries ===
  {
    id: 'jensen_huang',
    name: 'Jensen Huang',
    shortName: 'Huang',
    domain: 'GPU Computing',
    description: 'CEO of NVIDIA, pioneer of GPU computing for AI',
    color: '#76B041'
  },
  {
    id: 'elon_musk',
    name: 'Elon Musk',
    shortName: 'Musk',
    domain: 'Technology',
    description: 'CEO of Tesla/SpaceX, co-founder of OpenAI',
    color: '#B0BEC5'
  },
  {
    id: 'steve_jobs',
    name: 'Steve Jobs',
    shortName: 'Jobs',
    domain: 'Product Design',
    description: 'Apple co-founder, pioneer of personal computing',
    color: '#607D8B'
  },
  {
    id: 'john_carmack',
    name: 'John Carmack',
    shortName: 'Carmack',
    domain: 'Graphics & Systems',
    description: 'Pioneer of 3D graphics, Doom/Quake creator, Oculus CTO',
    color: '#FF7043'
  },

  // === Programming Language Pioneers ===
  {
    id: 'dennis_ritchie',
    name: 'Dennis Ritchie',
    shortName: 'Ritchie',
    domain: 'Programming Languages',
    description: 'Creator of C, co-developer of Unix',
    color: '#8D6E63'
  },
  {
    id: 'bjarne_stroustrup',
    name: 'Bjarne Stroustrup',
    shortName: 'Stroustrup',
    domain: 'Programming Languages',
    description: 'Creator of C++',
    color: '#A1887F'
  },
  {
    id: 'guido_van_rossum',
    name: 'Guido van Rossum',
    shortName: 'Guido',
    domain: 'Programming Languages',
    description: 'Creator of Python',
    color: '#FFD54F'
  },
  {
    id: 'james_gosling',
    name: 'James Gosling',
    shortName: 'Gosling',
    domain: 'Programming Languages',
    description: 'Creator of Java',
    color: '#FF8A65'
  },
  {
    id: 'grace_hopper',
    name: 'Grace Hopper',
    shortName: 'Hopper',
    domain: 'Compilers',
    description: 'Pioneer of compilers, COBOL development',
    color: '#4DB6AC'
  },

  // === Open Source Leaders ===
  {
    id: 'linus_torvalds',
    name: 'Linus Torvalds',
    shortName: 'Torvalds',
    domain: 'Operating Systems',
    description: 'Creator of Linux and Git',
    color: '#FDD835'
  },

  // === Physicists with AI Relevance ===
  {
    id: 'albert_einstein',
    name: 'Albert Einstein',
    shortName: 'Einstein',
    domain: 'Theoretical Physics',
    description: 'Relativity theory, quantum mechanics foundations',
    color: '#90A4AE'
  },

  // === LoRA/Efficiency Research ===
  {
    id: 'edward_hu',
    name: 'Edward Hu',
    shortName: 'Hu',
    domain: 'Efficient Learning',
    description: 'Co-creator of LoRA (Low-Rank Adaptation)',
    color: '#81C784'
  }
];

/**
 * Get a mind by its ID
 * @param {string} id - Mind ID
 * @returns {Mind|undefined}
 */
export function getMindById(id) {
  return MINDS.find(m => m.id === id);
}

/**
 * Get minds grouped by domain
 * @returns {Object.<string, Mind[]>}
 */
export function getMindsByDomain() {
  const grouped = {};
  for (const mind of MINDS) {
    if (!grouped[mind.domain]) {
      grouped[mind.domain] = [];
    }
    grouped[mind.domain].push(mind);
  }
  return grouped;
}

/**
 * Sort minds alphabetically by name
 * @returns {Mind[]}
 */
export function getMindsSorted() {
  return [...MINDS].sort((a, b) => a.name.localeCompare(b.name));
}

/**
 * Default export for convenience
 */
export default MINDS;
