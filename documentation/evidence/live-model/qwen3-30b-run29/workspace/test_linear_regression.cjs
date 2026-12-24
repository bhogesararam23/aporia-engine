/**
 * Test file for linearRegression function
 */

// Import the linearRegression function using require
const { linearRegression } = require('./src/linear_regression.js');

// Test case 1: Normal values
const data1 = [[0, 0], [1, 1], [2, 2], [3, 3], [4, 4]];
const result1 = linearRegression(data1);
console.log('Test case 1 (Normal values):', result1);

// Test case 2: Negative slope
const data2 = [[0, 4], [1, 3], [2, 2], [3, 1], [4, 0]];
const result2 = linearRegression(data2);
console.log('Test case 2 (Negative slope):', result2);

// Test case 3: Small values
const data3 = [[1, 2], [2, 3], [3, 4], [4, 5], [5, 6]];
const result3 = linearRegression(data3);
console.log('Test case 3 (Small values):', result3);

// Test case 4: Large values
const data4 = [[1000, 1000], [2000, 2000], [3000, 3000], [4000, 4000], [5000, 5000]];
const result4 = linearRegression(data4);
console.log('Test case 4 (Large values):', result4);

// Test case 5: Timestamp values with small differences
const data5 = [[1640995200000, 0], [1640995200001, 1], [1640995200002, 2], [1640995200003, 3], [1640995200004, 4]];
const result5 = linearRegression(data5);
console.log('Test case 5 (Timestamp values with small differences):', result5);

// Test case 6: Timestamp values with very large differences
const data6 = [[1640995200000, 0], [16409952000000, 1], [164099520000000, 2], [1640995200000000, 3], [16409952000000000, 4]];
const result6 = linearRegression(data6);
console.log('Test case 6 (Timestamp values with very large differences):', result6);
