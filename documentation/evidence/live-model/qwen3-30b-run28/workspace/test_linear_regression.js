/**
 * Test file for linearRegression function
 */

import linearRegression from '../src/linear_regression.js';

// Test case with timestamp values
const timestampData = [
  [1640995200000, 10],  // 2022-01-01 00:00:00 UTC
  [1640995201000, 11],  // 2022-01-01 00:00:01 UTC
  [1640995202000, 12],  // 2022-01-01 00:00:02 UTC
  [1640995203000, 13],  // 2022-01-01 00:00:03 UTC
  [1640995204000, 14]   // 2022-01-01 00:00:04 UTC
];

// Test case with negative slope
const negativeSlopeData = [
  [1640995200000, 14],  // 2022-01-01 00:00:00 UTC
  [1640995201000, 13],  // 2022-01-01 00:00:01 UTC
  [1640995202000, 12],  // 2022-01-01 00:00:02 UTC
  [1640995203000, 11],  // 2022-01-01 00:00:03 UTC
  [1640995204000, 10]   // 2022-01-01 00:00:04 UTC
];

// Test case with small time differences
const smallTimeDiffData = [
  [1640995200000, 10],  // 2022-01-01 00:00:00 UTC
  [1640995200001, 11],  // 2022-01-01 00:00:00.001 UTC
  [1640995200002, 12],  // 2022-01-01 00:00:00.002 UTC
  [1640995200003, 13],  // 2022-01-01 00:00:00.003 UTC
  [1640995200004, 14]   // 2022-01-01 00:00:00.004 UTC
];

// Run tests
console.log('Testing positive slope with timestamp values:');
const result1 = linearRegression(timestampData);
console.log(`Slope: ${result1.m}, Intercept: ${result1.b}`);
console.log(`Slope sign: ${Math.sign(result1.m)}`);

console.log('\nTesting negative slope with timestamp values:');
const result2 = linearRegression(negativeSlopeData);
console.log(`Slope: ${result2.m}, Intercept: ${result2.b}`);
console.log(`Slope sign: ${Math.sign(result2.m)}`);

console.log('\nTesting small time differences with timestamp values:');
const result3 = linearRegression(smallTimeDiffData);
console.log(`Slope: ${result3.m}, Intercept: ${result3.b}`);
console.log(`Slope sign: ${Math.sign(result3.m)}`);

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

if (Math.sign(result3.m) === 1) {
  console.log('\n✅ Test passed: Small time differences have correct sign');
} else {
  console.log('\n❌ Test failed: Small time differences have wrong sign');
}

// Export the test results for later analysis
export const testResults = {
  positiveSlope: result1,
  negativeSlope: result2,
  smallTimeDiff: result3
};