/**
 * Learning Discourses Lessons
 * Educational content about transformer mechanics
 *
 * Each lesson contains:
 * - id: Unique identifier (0-indexed)
 * - title: Lesson title
 * - summary: Brief description
 * - sections: Array of content sections with heading, content, and optional code
 * - diagram: ASCII diagram for visual explanation
 */

import lesson01 from './lesson-01.json';
import lesson02 from './lesson-02.json';
import lesson03 from './lesson-03.json';
import lesson04 from './lesson-04.json';
import lesson05 from './lesson-05.json';
import lesson06 from './lesson-06.json';
import lesson07 from './lesson-07.json';
import lesson08 from './lesson-08.json';
import lesson09 from './lesson-09.json';
import lesson10 from './lesson-10.json';
import lesson11 from './lesson-11.json';
import lesson12 from './lesson-12.json';
import lesson13 from './lesson-13.json';
import lesson14 from './lesson-14.json';
import lesson15 from './lesson-15.json';
import lesson16 from './lesson-16.json';
import lesson17 from './lesson-17.json';
import lesson18 from './lesson-18.json';
import lesson19 from './lesson-19.json';
import lesson20 from './lesson-20.json';
import lesson21 from './lesson-21.json';
import lesson22 from './lesson-22.json';
import lesson23 from './lesson-23.json';

/**
 * All lessons in order
 */
export const lessons = [
  lesson01,
  lesson02,
  lesson03,
  lesson04,
  lesson05,
  lesson06,
  lesson07,
  lesson08,
  lesson09,
  lesson10,
  lesson11,
  lesson12,
  lesson13,
  lesson14,
  lesson15,
  lesson16,
  lesson17,
  lesson18,
  lesson19,
  lesson20,
  lesson21,
  lesson22,
  lesson23
];

/**
 * Get lesson by ID
 * @param {number} id - Lesson ID (0-indexed)
 * @returns {Object|undefined} Lesson object or undefined if not found
 */
export function getLessonById(id) {
  return lessons.find(lesson => lesson.id === id);
}

/**
 * Get lesson by title (case-insensitive partial match)
 * @param {string} title - Search string
 * @returns {Object[]} Array of matching lessons
 */
export function searchLessonsByTitle(title) {
  const searchLower = title.toLowerCase();
  return lessons.filter(lesson =>
    lesson.title.toLowerCase().includes(searchLower)
  );
}

/**
 * Get lessons by category/topic (searches title and summary)
 * @param {string} topic - Topic to search for
 * @returns {Object[]} Array of matching lessons
 */
export function getLessonsByTopic(topic) {
  const searchLower = topic.toLowerCase();
  return lessons.filter(lesson =>
    lesson.title.toLowerCase().includes(searchLower) ||
    lesson.summary.toLowerCase().includes(searchLower)
  );
}

/**
 * Total number of lessons
 */
export const lessonCount = lessons.length;

export default lessons;
