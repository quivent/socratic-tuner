/**
 * Mind-Matrix Parameter Definitions
 *
 * 32-dimensional parameter space for routing queries to appropriate minds.
 *
 * Dimensions 0-4: Cognitive style parameters
 * Dimensions 5-31: Domain embeddings
 *
 * All values are in range [-1, 1]
 */

/**
 * @typedef {Object} ParamDimension
 * @property {string} name - Dimension identifier
 * @property {[number, number]} range - Value range
 * @property {string} description - What this dimension captures
 * @property {string} lowLabel - What -1 represents
 * @property {string} highLabel - What +1 represents
 */

/** @type {ParamDimension[]} */
export const PARAM_DIMENSIONS = [
  // === Cognitive Style Parameters (0-4) ===
  {
    name: 'empirical_theoretical',
    range: [-1, 1],
    description: 'Preference for empirical observation vs theoretical framework',
    lowLabel: 'Theoretical/Abstract',
    highLabel: 'Empirical/Experimental'
  },
  {
    name: 'concrete_abstract',
    range: [-1, 1],
    description: 'Concrete implementation focus vs abstract conceptualization',
    lowLabel: 'Abstract/Conceptual',
    highLabel: 'Concrete/Practical'
  },
  {
    name: 'questioning_declarative',
    range: [-1, 1],
    description: 'Teaching through questions vs declarative explanation',
    lowLabel: 'Declarative/Didactic',
    highLabel: 'Questioning/Socratic'
  },
  {
    name: 'reductionist_holistic',
    range: [-1, 1],
    description: 'Breaking down to parts vs seeing whole systems',
    lowLabel: 'Reductionist',
    highLabel: 'Holistic/Systems'
  },
  {
    name: 'builder_theorist',
    range: [-1, 1],
    description: 'Preference for building/creating vs theorizing',
    lowLabel: 'Theorist/Analyst',
    highLabel: 'Builder/Creator'
  },

  // === Domain Embeddings (5-31) ===
  {
    name: 'domain_physics',
    range: [-1, 1],
    description: 'Physics and physical sciences',
    lowLabel: 'Not physics',
    highLabel: 'Core physics'
  },
  {
    name: 'domain_mathematics',
    range: [-1, 1],
    description: 'Mathematics and formal systems',
    lowLabel: 'Not math',
    highLabel: 'Core math'
  },
  {
    name: 'domain_computer_science',
    range: [-1, 1],
    description: 'Computer science theory',
    lowLabel: 'Not CS',
    highLabel: 'Core CS'
  },
  {
    name: 'domain_ai_ml',
    range: [-1, 1],
    description: 'AI and machine learning',
    lowLabel: 'Not AI/ML',
    highLabel: 'Core AI/ML'
  },
  {
    name: 'domain_neuroscience',
    range: [-1, 1],
    description: 'Neuroscience and brain science',
    lowLabel: 'Not neuro',
    highLabel: 'Core neuro'
  },
  {
    name: 'domain_psychology',
    range: [-1, 1],
    description: 'Psychology and cognitive science',
    lowLabel: 'Not psych',
    highLabel: 'Core psych'
  },
  {
    name: 'domain_philosophy',
    range: [-1, 1],
    description: 'Philosophy and epistemology',
    lowLabel: 'Not philosophy',
    highLabel: 'Core philosophy'
  },
  {
    name: 'domain_engineering',
    range: [-1, 1],
    description: 'Engineering and applied science',
    lowLabel: 'Not engineering',
    highLabel: 'Core engineering'
  },
  {
    name: 'domain_systems',
    range: [-1, 1],
    description: 'Systems programming and OS',
    lowLabel: 'Not systems',
    highLabel: 'Core systems'
  },
  {
    name: 'domain_programming_languages',
    range: [-1, 1],
    description: 'Programming languages and compilers',
    lowLabel: 'Not PL',
    highLabel: 'Core PL'
  },
  {
    name: 'domain_graphics',
    range: [-1, 1],
    description: '3D graphics and visualization',
    lowLabel: 'Not graphics',
    highLabel: 'Core graphics'
  },
  {
    name: 'domain_performance',
    range: [-1, 1],
    description: 'Performance engineering and optimization',
    lowLabel: 'Not perf',
    highLabel: 'Core perf'
  },
  {
    name: 'domain_education',
    range: [-1, 1],
    description: 'Education and pedagogy',
    lowLabel: 'Not education',
    highLabel: 'Core education'
  },
  {
    name: 'domain_information_theory',
    range: [-1, 1],
    description: 'Information theory and communication',
    lowLabel: 'Not info theory',
    highLabel: 'Core info theory'
  },
  {
    name: 'domain_game_theory',
    range: [-1, 1],
    description: 'Game theory and economics',
    lowLabel: 'Not game theory',
    highLabel: 'Core game theory'
  },
  {
    name: 'domain_biology',
    range: [-1, 1],
    description: 'Biology and life sciences',
    lowLabel: 'Not biology',
    highLabel: 'Core biology'
  },
  {
    name: 'domain_chemistry',
    range: [-1, 1],
    description: 'Chemistry and materials',
    lowLabel: 'Not chemistry',
    highLabel: 'Core chemistry'
  },
  {
    name: 'domain_design',
    range: [-1, 1],
    description: 'Design and architecture',
    lowLabel: 'Not design',
    highLabel: 'Core design'
  },
  {
    name: 'domain_business',
    range: [-1, 1],
    description: 'Business and entrepreneurship',
    lowLabel: 'Not business',
    highLabel: 'Core business'
  },
  {
    name: 'domain_open_source',
    range: [-1, 1],
    description: 'Open source and community',
    lowLabel: 'Not open source',
    highLabel: 'Core open source'
  },
  {
    name: 'domain_cybernetics',
    range: [-1, 1],
    description: 'Cybernetics and control systems',
    lowLabel: 'Not cybernetics',
    highLabel: 'Core cybernetics'
  },
  {
    name: 'domain_logic',
    range: [-1, 1],
    description: 'Logic and formal reasoning',
    lowLabel: 'Not logic',
    highLabel: 'Core logic'
  },
  {
    name: 'domain_linguistics',
    range: [-1, 1],
    description: 'Linguistics and language',
    lowLabel: 'Not linguistics',
    highLabel: 'Core linguistics'
  },
  {
    name: 'domain_art',
    range: [-1, 1],
    description: 'Art and creativity',
    lowLabel: 'Not art',
    highLabel: 'Core art'
  },
  {
    name: 'domain_vision',
    range: [-1, 1],
    description: 'Computer vision and perception',
    lowLabel: 'Not vision',
    highLabel: 'Core vision'
  },
  {
    name: 'domain_nlp',
    range: [-1, 1],
    description: 'Natural language processing',
    lowLabel: 'Not NLP',
    highLabel: 'Core NLP'
  },
  {
    name: 'domain_hardware',
    range: [-1, 1],
    description: 'Hardware and architecture',
    lowLabel: 'Not hardware',
    highLabel: 'Core hardware'
  }
];

/**
 * 32-dimensional vectors for all 69 minds.
 *
 * Format: [
 *   empirical_theoretical, concrete_abstract, questioning_declarative,
 *   reductionist_holistic, builder_theorist,
 *   physics, math, cs, ai_ml, neuro, psych, philosophy, engineering,
 *   systems, pl, graphics, performance, education, info_theory, game_theory,
 *   biology, chemistry, design, business, open_source, cybernetics, logic,
 *   linguistics, art, vision, nlp, hardware
 * ]
 *
 * Values estimated based on each mind's identity, domain, and teaching style.
 */
export const MIND_VECTORS = {
  // === Information Theory & Computing Pioneers ===
  'ada-lovelace': [
    -0.3, -0.4, -0.2, 0.2, 0.3,  // cognitive: theoretical, abstract, declarative, slightly holistic, builder
    0.0, 0.7, 0.8, 0.2, 0.0, 0.0, 0.4, 0.3,  // domains: math, cs, some philosophy
    0.0, 0.2, 0.0, 0.0, 0.3, 0.0, 0.0,  // pl, education
    0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.4,  // logic
    0.3, 0.0, 0.0, 0.0, 0.0  // linguistics, art
  ],

  'alan-kay': [
    -0.4, -0.2, 0.5, 0.5, 0.7,  // theoretical, somewhat abstract, questioning, holistic, builder
    0.0, 0.3, 0.9, 0.3, 0.0, 0.3, 0.3, 0.4,  // cs heavy
    0.3, 0.8, 0.0, 0.0, 0.8, 0.0, 0.0,  // PL, education
    0.0, 0.0, 0.6, 0.2, 0.2, 0.0, 0.2,  // design
    0.0, 0.2, 0.0, 0.0, 0.0  // vision
  ],

  'alan-turing': [
    -0.5, -0.6, 0.1, -0.3, 0.2,  // theoretical, abstract, slightly questioning, reductionist
    0.0, 0.9, 0.9, 0.5, 0.1, 0.2, 0.4, 0.2,  // math, cs, some AI
    0.0, 0.2, 0.0, 0.0, 0.3, 0.0, 0.0,
    0.1, 0.0, 0.0, 0.0, 0.0, 0.2, 0.9,  // logic heavy
    0.0, 0.0, 0.0, 0.0, 0.0
  ],

  'albert-einstein': [
    -0.3, -0.8, 0.3, 0.6, -0.2,  // theoretical but grounded, very abstract, questioning, holistic
    0.95, 0.7, 0.0, 0.0, 0.0, 0.0, 0.8, 0.2,  // physics, philosophy
    0.0, 0.0, 0.0, 0.0, 0.4, 0.0, 0.0,  // education
    0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.3,  // logic
    0.0, 0.2, 0.0, 0.0, 0.0
  ],

  'andrej-karpathy': [
    0.4, 0.7, 0.2, -0.1, 0.8,  // empirical, concrete, some questioning, builder
    0.0, 0.4, 0.6, 0.95, 0.4, 0.1, 0.0, 0.5,  // AI/ML heavy
    0.2, 0.5, 0.0, 0.3, 0.9, 0.0, 0.0,  // education heavy
    0.0, 0.0, 0.0, 0.4, 0.6, 0.0, 0.2,  // open source, business
    0.0, 0.0, 0.8, 0.5, 0.3  // vision, NLP
  ],

  'andrew-ng': [
    0.3, 0.6, 0.0, 0.2, 0.5,  // empirical, concrete, balanced teaching, builder
    0.0, 0.5, 0.5, 0.9, 0.1, 0.2, 0.0, 0.4,  // AI/ML
    0.1, 0.3, 0.0, 0.0, 0.95, 0.0, 0.0,  // education heavy
    0.0, 0.0, 0.0, 0.7, 0.5, 0.0, 0.1,  // business
    0.0, 0.0, 0.4, 0.3, 0.2
  ],

  'bf-skinner': [
    0.9, 0.5, -0.3, -0.6, 0.2,  // very empirical, concrete, declarative, reductionist
    0.0, 0.1, 0.0, 0.3, 0.3, 0.95, 0.2, 0.1,  // psychology heavy
    0.0, 0.0, 0.0, 0.0, 0.6, 0.0, 0.0,  // education
    0.2, 0.0, 0.0, 0.0, 0.0, 0.1, 0.1,
    0.3, 0.0, 0.0, 0.0, 0.0
  ],

  'bjarne-stroustrup': [
    0.2, 0.7, -0.3, -0.2, 0.9,  // somewhat empirical, concrete, declarative, builder
    0.0, 0.3, 0.8, 0.0, 0.0, 0.0, 0.1, 0.6,  // CS, engineering
    0.6, 0.95, 0.0, 0.5, 0.4, 0.0, 0.0,  // PL heavy, systems
    0.0, 0.0, 0.2, 0.1, 0.2, 0.0, 0.2,
    0.0, 0.0, 0.0, 0.0, 0.0
  ],

  'brendan-gregg': [
    0.9, 0.9, 0.1, -0.4, 0.7,  // very empirical, very concrete, builder
    0.0, 0.1, 0.5, 0.0, 0.0, 0.0, 0.0, 0.7,  // engineering
    0.95, 0.2, 0.0, 0.95, 0.5, 0.0, 0.0,  // systems, performance
    0.0, 0.0, 0.0, 0.0, 0.5, 0.0, 0.0,  // open source
    0.0, 0.0, 0.3, 0.0, 0.2
  ],

  'buckminster-fuller': [
    0.1, -0.5, 0.3, 0.95, 0.8,  // balanced empirical/theoretical, abstract, holistic, builder
    0.4, 0.5, 0.0, 0.0, 0.0, 0.1, 0.4, 0.8,  // engineering, physics
    0.0, 0.0, 0.0, 0.0, 0.4, 0.0, 0.0,  // education
    0.0, 0.0, 0.9, 0.3, 0.0, 0.3, 0.1,  // design
    0.0, 0.5, 0.0, 0.0, 0.0
  ],

  'casey-muratori': [
    0.8, 0.95, -0.2, -0.5, 0.95,  // very empirical, very concrete, builder
    0.0, 0.1, 0.6, 0.0, 0.0, 0.0, 0.0, 0.7,  // engineering
    0.5, 0.4, 0.9, 0.95, 0.6, 0.0, 0.0,  // graphics, performance
    0.0, 0.0, 0.2, 0.0, 0.3, 0.0, 0.0,
    0.0, 0.0, 0.0, 0.0, 0.2
  ],

  'chris-lattner': [
    0.2, 0.6, -0.1, -0.1, 0.95,  // balanced, concrete, builder
    0.0, 0.3, 0.8, 0.5, 0.0, 0.0, 0.0, 0.7,  // CS, engineering
    0.3, 0.95, 0.0, 0.6, 0.3, 0.0, 0.0,  // PL, compilers
    0.0, 0.0, 0.2, 0.3, 0.6, 0.0, 0.2,  // open source
    0.0, 0.0, 0.0, 0.0, 0.3
  ],

  'christopher-alexander': [
    0.3, -0.3, 0.4, 0.9, 0.6,  // balanced, abstract, questioning, very holistic, builder
    0.0, 0.3, 0.3, 0.0, 0.0, 0.3, 0.5, 0.3,  // philosophy
    0.0, 0.3, 0.0, 0.0, 0.2, 0.0, 0.0,
    0.0, 0.0, 0.95, 0.0, 0.1, 0.2, 0.2,  // design
    0.3, 0.6, 0.0, 0.0, 0.0
  ],

  'claude-shannon': [
    0.4, 0.0, -0.4, -0.2, 0.5,  // empirical with theory, balanced concrete/abstract
    0.1, 0.9, 0.7, 0.2, 0.0, 0.0, 0.1, 0.7,  // math, CS, engineering
    0.0, 0.1, 0.0, 0.0, 0.1, 0.95, 0.1,  // information theory
    0.0, 0.0, 0.0, 0.0, 0.0, 0.3, 0.6,  // cybernetics, logic
    0.2, 0.0, 0.0, 0.0, 0.0
  ],

  'daniel-dennett': [
    -0.4, -0.6, 0.6, 0.3, -0.5,  // theoretical, abstract, questioning, theorist
    0.0, 0.1, 0.3, 0.5, 0.5, 0.6, 0.95, 0.0,  // philosophy, cogsci
    0.0, 0.0, 0.0, 0.0, 0.3, 0.0, 0.0,
    0.3, 0.0, 0.0, 0.0, 0.0, 0.1, 0.5,  // logic
    0.5, 0.0, 0.0, 0.2, 0.0
  ],

  'dave-ferrucci': [
    0.5, 0.5, 0.2, 0.4, 0.7,  // empirical, concrete, builder
    0.0, 0.2, 0.6, 0.9, 0.1, 0.3, 0.2, 0.5,  // AI heavy
    0.1, 0.2, 0.0, 0.2, 0.3, 0.1, 0.0,
    0.0, 0.0, 0.1, 0.4, 0.0, 0.1, 0.4,  // logic
    0.3, 0.0, 0.0, 0.9, 0.0  // NLP heavy
  ],

  'david-marr': [
    0.0, -0.4, -0.1, -0.1, -0.2,  // balanced, abstract, theorist
    0.2, 0.5, 0.6, 0.4, 0.9, 0.6, 0.3, 0.1,  // neuroscience, cogsci
    0.0, 0.0, 0.0, 0.0, 0.2, 0.0, 0.0,
    0.1, 0.0, 0.0, 0.0, 0.0, 0.2, 0.3,
    0.0, 0.0, 0.9, 0.0, 0.0  // vision
  ],

  'demis-hassabis': [
    0.3, 0.3, 0.1, 0.5, 0.7,  // empirical, concrete, holistic, builder
    0.1, 0.4, 0.6, 0.95, 0.6, 0.4, 0.2, 0.4,  // AI, neuroscience
    0.0, 0.2, 0.0, 0.2, 0.3, 0.3, 0.0,  // game theory
    0.3, 0.0, 0.2, 0.6, 0.2, 0.1, 0.2,  // business
    0.0, 0.0, 0.3, 0.2, 0.0
  ],

  'dennis-ritchie': [
    0.4, 0.8, -0.4, -0.3, 0.95,  // empirical, very concrete, declarative, builder
    0.0, 0.2, 0.8, 0.0, 0.0, 0.0, 0.0, 0.7,  // CS, engineering
    0.95, 0.9, 0.0, 0.3, 0.2, 0.0, 0.0,  // systems, PL
    0.0, 0.0, 0.0, 0.0, 0.4, 0.0, 0.1,  // open source
    0.0, 0.0, 0.0, 0.0, 0.0
  ],

  'donald-hebb': [
    0.8, 0.3, -0.2, -0.2, 0.1,  // very empirical, balanced, theorist side
    0.0, 0.2, 0.1, 0.4, 0.95, 0.7, 0.2, 0.0,  // neuroscience, psychology
    0.0, 0.0, 0.0, 0.0, 0.3, 0.0, 0.0,
    0.5, 0.0, 0.0, 0.0, 0.0, 0.2, 0.2,  // biology
    0.0, 0.0, 0.0, 0.0, 0.0
  ],

  'donald-knuth': [
    0.1, 0.4, -0.5, -0.6, 0.5,  // balanced, concrete, declarative, reductionist
    0.0, 0.95, 0.95, 0.1, 0.0, 0.0, 0.1, 0.3,  // math, CS
    0.1, 0.5, 0.0, 0.3, 0.6, 0.0, 0.0,  // education
    0.0, 0.0, 0.4, 0.0, 0.0, 0.0, 0.6,  // design (typography), logic
    0.3, 0.3, 0.0, 0.0, 0.0
  ],

  'douglas-hofstadter': [
    -0.5, -0.7, 0.5, 0.6, -0.4,  // theoretical, very abstract, questioning, holistic
    0.0, 0.5, 0.5, 0.6, 0.2, 0.7, 0.8, 0.0,  // philosophy, cogsci, AI
    0.0, 0.2, 0.0, 0.0, 0.4, 0.0, 0.0,
    0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.7,  // logic
    0.5, 0.6, 0.0, 0.1, 0.0  // art, linguistics
  ],

  'edward-hu': [
    0.5, 0.6, -0.2, -0.3, 0.6,  // empirical, concrete, builder
    0.0, 0.5, 0.5, 0.95, 0.0, 0.0, 0.0, 0.4,  // AI/ML
    0.0, 0.2, 0.0, 0.4, 0.4, 0.0, 0.0,  // performance
    0.0, 0.0, 0.0, 0.2, 0.4, 0.0, 0.1,
    0.0, 0.0, 0.2, 0.3, 0.0
  ],

  'elon-musk': [
    0.3, 0.7, 0.2, 0.4, 0.95,  // empirical, concrete, builder
    0.4, 0.2, 0.3, 0.5, 0.0, 0.0, 0.1, 0.8,  // engineering, physics
    0.2, 0.1, 0.0, 0.3, 0.2, 0.0, 0.0,
    0.0, 0.0, 0.5, 0.95, 0.3, 0.0, 0.0,  // design, business
    0.0, 0.0, 0.0, 0.0, 0.5  // hardware
  ],

  'eric-kandel': [
    0.95, 0.6, -0.2, -0.5, 0.2,  // very empirical, concrete, reductionist
    0.0, 0.1, 0.0, 0.1, 0.95, 0.5, 0.1, 0.0,  // neuroscience
    0.0, 0.0, 0.0, 0.0, 0.3, 0.0, 0.0,
    0.7, 0.3, 0.0, 0.0, 0.0, 0.0, 0.0,  // biology
    0.0, 0.0, 0.0, 0.0, 0.0
  ],

  'fabrice-bellard': [
    0.6, 0.95, -0.5, -0.5, 0.95,  // empirical, very concrete, declarative, builder
    0.0, 0.3, 0.7, 0.2, 0.0, 0.0, 0.0, 0.8,  // CS, engineering
    0.9, 0.4, 0.3, 0.8, 0.0, 0.0, 0.0,  // systems, graphics, performance
    0.0, 0.0, 0.0, 0.0, 0.5, 0.0, 0.1,  // open source
    0.0, 0.0, 0.2, 0.0, 0.2
  ],

  'fei-fei-li': [
    0.6, 0.5, 0.2, 0.3, 0.6,  // empirical, concrete, builder
    0.0, 0.3, 0.5, 0.9, 0.2, 0.3, 0.3, 0.3,  // AI, some philosophy (ethics)
    0.0, 0.1, 0.0, 0.1, 0.7, 0.0, 0.0,  // education
    0.0, 0.0, 0.0, 0.3, 0.3, 0.0, 0.1,
    0.0, 0.0, 0.95, 0.2, 0.0  // vision
  ],

  'geoffrey-hinton': [
    0.4, 0.2, 0.2, 0.1, 0.5,  // empirical, balanced, builder
    0.1, 0.5, 0.5, 0.95, 0.5, 0.4, 0.2, 0.3,  // AI, neuroscience
    0.0, 0.1, 0.0, 0.2, 0.5, 0.0, 0.0,  // education
    0.3, 0.0, 0.0, 0.2, 0.3, 0.1, 0.2,
    0.0, 0.0, 0.5, 0.3, 0.0  // vision
  ],

  'george-hotz': [
    0.7, 0.95, 0.3, -0.4, 0.95,  // very empirical, very concrete, questioning, builder
    0.0, 0.2, 0.7, 0.7, 0.0, 0.0, 0.0, 0.6,  // CS, AI
    0.6, 0.4, 0.2, 0.9, 0.4, 0.0, 0.0,  // systems, performance
    0.0, 0.0, 0.1, 0.4, 0.8, 0.0, 0.1,  // open source
    0.0, 0.0, 0.5, 0.0, 0.3  // vision
  ],

  'grace-hopper': [
    0.5, 0.7, 0.1, -0.2, 0.9,  // empirical, concrete, builder
    0.0, 0.4, 0.8, 0.1, 0.0, 0.0, 0.1, 0.6,  // CS, engineering
    0.3, 0.9, 0.0, 0.2, 0.5, 0.0, 0.0,  // PL, compilers
    0.0, 0.0, 0.0, 0.3, 0.1, 0.0, 0.2,
    0.3, 0.0, 0.0, 0.2, 0.0
  ],

  'guido-van-rossum': [
    0.3, 0.8, -0.2, -0.1, 0.9,  // balanced, very concrete, builder
    0.0, 0.2, 0.8, 0.2, 0.0, 0.0, 0.1, 0.5,  // CS
    0.3, 0.95, 0.0, 0.2, 0.5, 0.0, 0.0,  // PL
    0.0, 0.0, 0.3, 0.1, 0.7, 0.0, 0.1,  // design, open source
    0.0, 0.0, 0.0, 0.0, 0.0
  ],

  'herbert-simon': [
    0.2, -0.2, 0.2, 0.4, 0.2,  // balanced, theorist
    0.0, 0.4, 0.6, 0.7, 0.1, 0.7, 0.4, 0.2,  // AI, psychology
    0.0, 0.1, 0.0, 0.0, 0.5, 0.1, 0.5,  // education, game theory
    0.0, 0.0, 0.0, 0.4, 0.0, 0.1, 0.4,  // business
    0.0, 0.0, 0.0, 0.2, 0.0
  ],

  'hugo-touvron': [
    0.6, 0.6, -0.2, -0.1, 0.7,  // empirical, concrete, builder
    0.0, 0.4, 0.5, 0.95, 0.0, 0.0, 0.0, 0.4,  // AI
    0.0, 0.2, 0.0, 0.5, 0.3, 0.0, 0.0,  // performance
    0.0, 0.0, 0.0, 0.2, 0.7, 0.0, 0.1,  // open source
    0.0, 0.0, 0.2, 0.5, 0.0
  ],

  'ilya-sutskever': [
    0.3, 0.3, 0.1, 0.2, 0.5,  // balanced
    0.0, 0.6, 0.5, 0.95, 0.2, 0.2, 0.2, 0.3,  // AI, math
    0.0, 0.1, 0.0, 0.3, 0.3, 0.0, 0.0,
    0.0, 0.0, 0.0, 0.4, 0.3, 0.0, 0.2,
    0.0, 0.0, 0.3, 0.6, 0.0  // NLP
  ],

  'ivan-pavlov': [
    0.95, 0.6, -0.5, -0.7, 0.3,  // very empirical, concrete, declarative, reductionist
    0.0, 0.1, 0.0, 0.1, 0.4, 0.8, 0.1, 0.0,  // psychology
    0.0, 0.0, 0.0, 0.0, 0.3, 0.0, 0.0,
    0.6, 0.0, 0.0, 0.0, 0.0, 0.0, 0.1,  // biology
    0.0, 0.0, 0.0, 0.0, 0.0
  ],

  'j-robert-oppenheimer': [
    0.2, -0.3, 0.2, 0.6, 0.3,  // balanced, abstract, holistic
    0.9, 0.5, 0.0, 0.0, 0.0, 0.2, 0.5, 0.4,  // physics
    0.0, 0.0, 0.0, 0.0, 0.4, 0.0, 0.1,
    0.0, 0.0, 0.0, 0.4, 0.0, 0.0, 0.2,  // leadership
    0.4, 0.3, 0.0, 0.0, 0.0
  ],

  'james-gosling': [
    0.4, 0.8, -0.3, -0.1, 0.9,  // empirical, very concrete, builder
    0.0, 0.2, 0.8, 0.1, 0.0, 0.0, 0.0, 0.6,  // CS, engineering
    0.4, 0.95, 0.0, 0.4, 0.3, 0.0, 0.0,  // systems, PL
    0.0, 0.0, 0.0, 0.3, 0.3, 0.0, 0.2,
    0.0, 0.0, 0.0, 0.0, 0.0
  ],

  'jeff-dean': [
    0.5, 0.7, -0.2, 0.3, 0.9,  // empirical, concrete, holistic, builder
    0.0, 0.3, 0.8, 0.7, 0.0, 0.0, 0.0, 0.8,  // CS, AI, engineering
    0.8, 0.2, 0.0, 0.8, 0.3, 0.0, 0.0,  // systems, performance
    0.0, 0.0, 0.0, 0.5, 0.4, 0.0, 0.1,
    0.0, 0.0, 0.2, 0.2, 0.3  // hardware
  ],

  'jensen-huang': [
    0.4, 0.6, -0.1, 0.4, 0.8,  // empirical, concrete, holistic, builder
    0.2, 0.2, 0.5, 0.7, 0.0, 0.0, 0.1, 0.7,  // engineering
    0.3, 0.1, 0.5, 0.7, 0.2, 0.0, 0.0,  // graphics, performance
    0.0, 0.0, 0.2, 0.95, 0.2, 0.0, 0.0,  // business
    0.0, 0.0, 0.3, 0.0, 0.9  // hardware
  ],

  'john-carmack': [
    0.7, 0.95, 0.2, -0.4, 0.95,  // very empirical, very concrete, builder
    0.3, 0.4, 0.7, 0.3, 0.0, 0.0, 0.0, 0.8,  // physics, CS, engineering
    0.3, 0.3, 0.95, 0.95, 0.4, 0.0, 0.0,  // graphics, performance
    0.0, 0.0, 0.0, 0.4, 0.4, 0.0, 0.1,
    0.0, 0.0, 0.3, 0.0, 0.3  // hardware
  ],

  'john-mccarthy': [
    -0.3, -0.4, 0.1, 0.2, 0.6,  // theoretical, abstract, builder
    0.0, 0.7, 0.9, 0.9, 0.0, 0.2, 0.4, 0.2,  // math, CS, AI
    0.2, 0.8, 0.0, 0.0, 0.4, 0.0, 0.0,  // PL
    0.0, 0.0, 0.0, 0.1, 0.2, 0.1, 0.7,  // logic
    0.3, 0.0, 0.0, 0.2, 0.0
  ],

  'john-nash': [
    -0.4, -0.7, -0.3, -0.3, -0.2,  // theoretical, very abstract, theorist
    0.0, 0.95, 0.1, 0.0, 0.0, 0.1, 0.1, 0.0,  // math
    0.0, 0.0, 0.0, 0.0, 0.1, 0.1, 0.95,  // game theory
    0.0, 0.0, 0.0, 0.3, 0.0, 0.0, 0.5,  // economics
    0.0, 0.0, 0.0, 0.0, 0.0
  ],

  'john-von-neumann': [
    -0.2, -0.5, -0.3, 0.2, 0.4,  // theoretical, abstract
    0.6, 0.95, 0.8, 0.3, 0.0, 0.0, 0.2, 0.5,  // math, physics, CS
    0.2, 0.2, 0.0, 0.2, 0.2, 0.2, 0.8,  // game theory
    0.0, 0.0, 0.0, 0.2, 0.0, 0.1, 0.8,  // logic
    0.0, 0.0, 0.0, 0.0, 0.3
  ],

  'karl-friston': [
    -0.2, -0.6, -0.1, 0.8, -0.2,  // theoretical, abstract, holistic, theorist
    0.3, 0.5, 0.3, 0.5, 0.9, 0.4, 0.5, 0.1,  // neuroscience, philosophy
    0.0, 0.0, 0.0, 0.0, 0.2, 0.5, 0.0,  // info theory
    0.4, 0.0, 0.0, 0.0, 0.0, 0.6, 0.2,  // cybernetics
    0.0, 0.0, 0.1, 0.0, 0.0
  ],

  'ken-thompson': [
    0.5, 0.9, -0.4, -0.4, 0.95,  // empirical, very concrete, builder
    0.0, 0.2, 0.8, 0.0, 0.0, 0.0, 0.0, 0.7,  // CS, engineering
    0.95, 0.7, 0.0, 0.4, 0.2, 0.0, 0.0,  // systems, PL
    0.0, 0.0, 0.0, 0.0, 0.6, 0.0, 0.1,  // open source
    0.0, 0.0, 0.0, 0.0, 0.0
  ],

  'kurt-godel': [
    -0.8, -0.95, -0.3, -0.6, -0.7,  // very theoretical, very abstract, theorist
    0.0, 0.95, 0.4, 0.0, 0.0, 0.0, 0.8, 0.0,  // math, philosophy
    0.0, 0.1, 0.0, 0.0, 0.1, 0.0, 0.0,
    0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.95,  // logic
    0.0, 0.0, 0.0, 0.0, 0.0
  ],

  'leonardo-da-vinci': [
    0.5, 0.4, 0.3, 0.9, 0.95,  // empirical, concrete, holistic, builder
    0.5, 0.4, 0.0, 0.0, 0.3, 0.2, 0.3, 0.9,  // physics, engineering
    0.0, 0.0, 0.0, 0.0, 0.3, 0.0, 0.0,
    0.4, 0.2, 0.9, 0.0, 0.0, 0.0, 0.1,  // design
    0.0, 0.95, 0.5, 0.0, 0.0  // art, vision
  ],

  'linus-torvalds': [
    0.6, 0.9, 0.3, -0.3, 0.95,  // empirical, very concrete, questioning, builder
    0.0, 0.1, 0.7, 0.0, 0.0, 0.0, 0.0, 0.7,  // CS, engineering
    0.95, 0.4, 0.0, 0.4, 0.2, 0.0, 0.0,  // systems
    0.0, 0.0, 0.1, 0.2, 0.95, 0.0, 0.0,  // open source
    0.0, 0.0, 0.0, 0.0, 0.1
  ],

  'llama-collective': [
    0.5, 0.5, 0.0, 0.3, 0.7,  // balanced
    0.0, 0.4, 0.5, 0.95, 0.1, 0.1, 0.1, 0.4,  // AI
    0.1, 0.2, 0.0, 0.4, 0.4, 0.0, 0.0,
    0.0, 0.0, 0.0, 0.2, 0.8, 0.0, 0.1,  // open source
    0.0, 0.0, 0.2, 0.6, 0.0  // NLP
  ],

  'marie-curie': [
    0.95, 0.8, -0.3, -0.5, 0.7,  // very empirical, concrete, declarative, reductionist, builder
    0.7, 0.3, 0.0, 0.0, 0.0, 0.0, 0.1, 0.3,  // physics
    0.0, 0.0, 0.0, 0.0, 0.3, 0.0, 0.0,
    0.2, 0.9, 0.0, 0.0, 0.0, 0.0, 0.1,  // chemistry
    0.0, 0.0, 0.0, 0.0, 0.0
  ],

  'martin-thompson': [
    0.8, 0.9, -0.1, -0.4, 0.8,  // very empirical, very concrete, builder
    0.1, 0.2, 0.6, 0.1, 0.0, 0.0, 0.0, 0.7,  // CS, engineering
    0.7, 0.2, 0.0, 0.95, 0.4, 0.0, 0.0,  // systems, performance
    0.0, 0.0, 0.0, 0.3, 0.4, 0.0, 0.1,
    0.0, 0.0, 0.0, 0.0, 0.3  // hardware
  ],

  'marvin-minsky': [
    -0.3, -0.4, 0.3, 0.5, 0.4,  // theoretical, abstract, questioning, holistic
    0.0, 0.4, 0.7, 0.9, 0.3, 0.6, 0.4, 0.2,  // AI, cogsci
    0.0, 0.2, 0.0, 0.0, 0.5, 0.0, 0.0,  // education
    0.0, 0.0, 0.0, 0.1, 0.1, 0.3, 0.3,
    0.2, 0.2, 0.2, 0.2, 0.0
  ],

  'michael-hasselmo': [
    0.8, 0.5, -0.2, 0.2, 0.3,  // very empirical
    0.0, 0.3, 0.2, 0.3, 0.95, 0.4, 0.1, 0.1,  // neuroscience
    0.0, 0.0, 0.0, 0.0, 0.3, 0.0, 0.0,
    0.4, 0.1, 0.0, 0.0, 0.0, 0.1, 0.1,
    0.0, 0.0, 0.0, 0.0, 0.0
  ],

  'mike-acton': [
    0.9, 0.95, 0.3, -0.6, 0.95,  // very empirical, very concrete, questioning, reductionist, builder
    0.0, 0.1, 0.5, 0.0, 0.0, 0.0, 0.0, 0.6,  // engineering
    0.4, 0.2, 0.6, 0.95, 0.5, 0.0, 0.0,  // graphics, performance
    0.0, 0.0, 0.0, 0.1, 0.2, 0.0, 0.0,
    0.0, 0.0, 0.1, 0.0, 0.4  // hardware
  ],

  'mikhail-bakhtin': [
    -0.5, -0.7, 0.5, 0.6, -0.6,  // theoretical, abstract, questioning, holistic, theorist
    0.0, 0.0, 0.0, 0.0, 0.0, 0.3, 0.8, 0.0,  // philosophy
    0.0, 0.0, 0.0, 0.0, 0.3, 0.0, 0.0,
    0.0, 0.0, 0.1, 0.0, 0.0, 0.0, 0.2,
    0.9, 0.4, 0.0, 0.3, 0.0  // linguistics, art
  ],

  'nikola-tesla': [
    0.6, 0.5, -0.2, 0.3, 0.95,  // empirical, concrete, builder
    0.9, 0.4, 0.0, 0.0, 0.0, 0.0, 0.1, 0.95,  // physics, engineering
    0.0, 0.0, 0.0, 0.0, 0.2, 0.0, 0.0,
    0.0, 0.0, 0.2, 0.3, 0.0, 0.2, 0.1,
    0.0, 0.2, 0.0, 0.0, 0.5  // hardware
  ],

  'norbert-wiener': [
    -0.1, -0.4, -0.1, 0.8, 0.1,  // balanced, abstract, very holistic
    0.3, 0.7, 0.4, 0.4, 0.3, 0.2, 0.4, 0.5,  // math, physics
    0.0, 0.0, 0.0, 0.0, 0.3, 0.5, 0.0,  // info theory
    0.0, 0.0, 0.0, 0.1, 0.0, 0.95, 0.3,  // cybernetics
    0.0, 0.0, 0.0, 0.0, 0.0
  ],

  'paulo-freire': [
    0.2, 0.3, 0.8, 0.6, 0.2,  // balanced, questioning, holistic
    0.0, 0.0, 0.0, 0.0, 0.0, 0.5, 0.7, 0.0,  // psychology, philosophy
    0.0, 0.0, 0.0, 0.0, 0.95, 0.0, 0.0,  // education
    0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.1,
    0.4, 0.0, 0.0, 0.0, 0.0  // linguistics
  ],

  'richard-feynman': [
    0.6, 0.5, 0.8, -0.2, 0.4,  // empirical, balanced, very questioning
    0.95, 0.7, 0.2, 0.0, 0.0, 0.0, 0.3, 0.3,  // physics, math
    0.0, 0.0, 0.0, 0.0, 0.9, 0.2, 0.0,  // education
    0.3, 0.1, 0.0, 0.0, 0.0, 0.0, 0.2,
    0.0, 0.1, 0.0, 0.0, 0.0
  ],

  'santiago-ramon-y-cajal': [
    0.95, 0.7, -0.3, -0.4, 0.4,  // very empirical, concrete
    0.0, 0.1, 0.0, 0.0, 0.95, 0.2, 0.1, 0.0,  // neuroscience
    0.0, 0.0, 0.0, 0.0, 0.3, 0.0, 0.0,
    0.5, 0.2, 0.0, 0.0, 0.0, 0.0, 0.0,  // biology
    0.0, 0.6, 0.5, 0.0, 0.0  // art (scientific illustration), vision
  ],

  'seymour-cray': [
    0.7, 0.9, -0.4, -0.3, 0.95,  // empirical, very concrete, builder
    0.4, 0.3, 0.7, 0.0, 0.0, 0.0, 0.0, 0.9,  // CS, engineering, physics
    0.3, 0.1, 0.0, 0.95, 0.1, 0.0, 0.0,  // systems, performance
    0.0, 0.0, 0.0, 0.3, 0.0, 0.0, 0.0,
    0.0, 0.0, 0.0, 0.0, 0.95  // hardware
  ],

  'socrates': [
    -0.8, -0.7, 0.95, -0.5, -0.8,  // theoretical, abstract, very questioning, theorist
    0.0, 0.1, 0.0, 0.0, 0.0, 0.3, 0.95, 0.0,  // philosophy
    0.0, 0.0, 0.0, 0.0, 0.7, 0.0, 0.0,  // education
    0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.6,  // logic
    0.2, 0.0, 0.0, 0.0, 0.0
  ],

  'steve-jobs': [
    0.3, 0.7, 0.4, 0.5, 0.9,  // balanced, concrete, questioning, holistic, builder
    0.0, 0.0, 0.3, 0.1, 0.0, 0.2, 0.1, 0.4,  // CS
    0.0, 0.0, 0.0, 0.0, 0.2, 0.0, 0.0,
    0.0, 0.0, 0.95, 0.95, 0.0, 0.0, 0.0,  // design, business
    0.0, 0.3, 0.0, 0.0, 0.3
  ],

  'terrence-sejnowski': [
    0.4, 0.2, 0.1, 0.5, 0.4,  // balanced
    0.1, 0.4, 0.4, 0.8, 0.9, 0.4, 0.2, 0.2,  // neuroscience, AI
    0.0, 0.0, 0.0, 0.1, 0.4, 0.0, 0.0,
    0.3, 0.0, 0.0, 0.0, 0.2, 0.2, 0.2,
    0.0, 0.0, 0.3, 0.0, 0.0
  ],

  'the-assembler': [
    0.0, 0.0, 0.3, 0.9, 0.1,  // neutral cognitive, holistic, meta
    0.1, 0.2, 0.3, 0.4, 0.3, 0.3, 0.5, 0.2,  // balanced across domains
    0.2, 0.2, 0.1, 0.1, 0.4, 0.2, 0.2,
    0.2, 0.1, 0.3, 0.2, 0.3, 0.2, 0.3,
    0.2, 0.1, 0.2, 0.3, 0.1
  ],

  'thomas-kuhn': [
    -0.4, -0.6, 0.4, 0.5, -0.6,  // theoretical, abstract, questioning, holistic, theorist
    0.3, 0.1, 0.1, 0.0, 0.0, 0.3, 0.9, 0.0,  // philosophy
    0.0, 0.0, 0.0, 0.0, 0.4, 0.0, 0.0,  // education
    0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.3,
    0.2, 0.0, 0.0, 0.0, 0.0
  ],

  'warren-mcculloch': [
    0.1, -0.4, -0.2, 0.3, 0.3,  // balanced, abstract
    0.0, 0.5, 0.5, 0.5, 0.8, 0.3, 0.4, 0.2,  // neuroscience, CS
    0.0, 0.0, 0.0, 0.0, 0.2, 0.3, 0.0,
    0.2, 0.0, 0.0, 0.0, 0.0, 0.7, 0.7,  // cybernetics, logic
    0.0, 0.0, 0.0, 0.0, 0.0
  ],

  'yann-lecun': [
    0.5, 0.5, 0.2, 0.1, 0.7,  // empirical, balanced, builder
    0.1, 0.5, 0.5, 0.95, 0.3, 0.2, 0.1, 0.5,  // AI
    0.0, 0.2, 0.0, 0.3, 0.4, 0.0, 0.0,
    0.1, 0.0, 0.0, 0.3, 0.4, 0.0, 0.2,
    0.0, 0.0, 0.9, 0.2, 0.0  // vision
  ],

  'yoshua-bengio': [
    0.2, 0.1, 0.1, 0.3, 0.5,  // balanced
    0.0, 0.6, 0.5, 0.95, 0.2, 0.2, 0.2, 0.3,  // AI, math
    0.0, 0.1, 0.0, 0.2, 0.5, 0.1, 0.0,  // education
    0.0, 0.0, 0.0, 0.2, 0.5, 0.0, 0.3,  // open source
    0.0, 0.0, 0.3, 0.6, 0.0  // NLP
  ]
};

/**
 * Get dimension info by index or name
 * @param {number|string} key - Index or name
 * @returns {ParamDimension|undefined}
 */
export function getDimension(key) {
  if (typeof key === 'number') {
    return PARAM_DIMENSIONS[key];
  }
  return PARAM_DIMENSIONS.find(d => d.name === key);
}

/**
 * Get dimension index by name
 * @param {string} name - Dimension name
 * @returns {number}
 */
export function getDimensionIndex(name) {
  return PARAM_DIMENSIONS.findIndex(d => d.name === name);
}

/**
 * Get list of all mind IDs
 * @returns {string[]}
 */
export function getMindIds() {
  return Object.keys(MIND_VECTORS);
}

/**
 * Get vector for a specific mind
 * @param {string} mindId - Mind identifier
 * @returns {number[]|undefined}
 */
export function getMindVector(mindId) {
  return MIND_VECTORS[mindId];
}

/**
 * Update a mind's vector (for learning/adaptation)
 * @param {string} mindId - Mind identifier
 * @param {number[]} vector - New 32-dimensional vector
 */
export function setMindVector(mindId, vector) {
  if (vector.length !== 32) {
    throw new Error(`Vector must have 32 dimensions, got ${vector.length}`);
  }
  MIND_VECTORS[mindId] = vector;
}

/**
 * Get a specific parameter value for a mind
 * @param {string} mindId - Mind identifier
 * @param {string} paramName - Parameter name
 * @returns {number|undefined}
 */
export function getMindParam(mindId, paramName) {
  const vector = MIND_VECTORS[mindId];
  if (!vector) return undefined;
  const idx = getDimensionIndex(paramName);
  if (idx === -1) return undefined;
  return vector[idx];
}

/**
 * Get cognitive style parameters (first 5) for a mind
 * @param {string} mindId - Mind identifier
 * @returns {Object|undefined}
 */
export function getCognitiveStyle(mindId) {
  const vector = MIND_VECTORS[mindId];
  if (!vector) return undefined;

  return {
    empirical_theoretical: vector[0],
    concrete_abstract: vector[1],
    questioning_declarative: vector[2],
    reductionist_holistic: vector[3],
    builder_theorist: vector[4]
  };
}

/**
 * Get domain embedding (dimensions 5-31) for a mind
 * @param {string} mindId - Mind identifier
 * @returns {Object|undefined}
 */
export function getDomainEmbedding(mindId) {
  const vector = MIND_VECTORS[mindId];
  if (!vector) return undefined;

  const domains = {};
  for (let i = 5; i < 32; i++) {
    const dim = PARAM_DIMENSIONS[i];
    domains[dim.name.replace('domain_', '')] = vector[i];
  }
  return domains;
}

/**
 * Find minds most similar to a given vector
 * @param {number[]} targetVector - 32-dimensional query vector
 * @param {number} topK - Number of minds to return
 * @returns {Array<{mindId: string, similarity: number}>}
 */
export function findSimilarMinds(targetVector, topK = 5) {
  const similarities = [];

  for (const [mindId, vector] of Object.entries(MIND_VECTORS)) {
    const similarity = cosineSimilarity(targetVector, vector);
    similarities.push({ mindId, similarity });
  }

  similarities.sort((a, b) => b.similarity - a.similarity);
  return similarities.slice(0, topK);
}

/**
 * Compute cosine similarity between two vectors
 * @param {number[]} a - First vector
 * @param {number[]} b - Second vector
 * @returns {number}
 */
function cosineSimilarity(a, b) {
  let dotProduct = 0;
  let normA = 0;
  let normB = 0;

  for (let i = 0; i < a.length; i++) {
    dotProduct += a[i] * b[i];
    normA += a[i] * a[i];
    normB += b[i] * b[i];
  }

  const denominator = Math.sqrt(normA) * Math.sqrt(normB);
  if (denominator === 0) return 0;
  return dotProduct / denominator;
}

export { cosineSimilarity };
