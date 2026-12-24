/**
 * Test file for linearRegression with large x values
 */

import linearRegression from '../src/linear_regression.js';

// Test case with large x values
const largeXData = [
  [1000000, 10],  // Large x value
  [1000001, 11],  // Large x value
  [1000002, 12],  // Large x value
  [1000003, 13],  // Large x value
  [1000004, 14]   // Large x value
];

// Test case with negative slope
const negativeSlopeLargeXData = [
  [1000000, 14],  // Large x value
  [1000001, 13],  // Large x value
  [1000002, 12],  // Large x value
  [1000003, 11],  // Large x value
  [1000004, 10]   // Large x value
];

// Run tests
console.log('Testing positive slope with large x values:');
const result1 = linearRegression(largeXData);
console.log(`Slope: ${result1.m}, Intercept: ${result1.b}`);
console.log(`Slope sign: ${Math.sign(result1.m)}`);

console.log('\nTesting negative slope with large x values:');
const result2 = linearRegression(negativeSlopeLargeXData);
console.log(`Slope: ${result2.m}, Intercept: ${result2.b}`);
console.log(`Slope sign: ${Math.sign(result2.m)}`);

// Verify the results
if (Math.sign(result1.m) === 1) {
  console.log('\n✅ Test passed: Positive slope has correct sign');
} else {
  console.log('\n❌ Test failed: Positive slope has wrong sign');
}

if (Math.sign(result2.m) === -1) {
  console.log('\n✅ Test passed: Negative slope has correct sign');
} else {
  console.log('\n❌ Test failed: Negative slope has wrong sign');
}

// Export the test results for later analysis
export const testResults = {
  positiveSlope: result1,
  negativeSlope: result2
};