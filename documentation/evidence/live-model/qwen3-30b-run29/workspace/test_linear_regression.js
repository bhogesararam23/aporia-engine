/**
 * Test file for linearRegression function
 */

// Import the linearRegression function using require instead of import
const linearRegression = require('../src/linear_regression.js');

// Test case 1: Normal values
const data1 = [[0, 0], [1, 1], [2, 2], [3, 3]];
const result1 = linearRegression(data1);
console.log('Test 1 (Normal values):', result1);

// Test case 2: Timestamp values (positive slope)
const data2 = [[1640995200000, 0], [1640995200001, 1], [1640995200002, 2], [1640995200003, 3]];
const result2 = linearRegression(data2);
console.log('Test 2 (Timestamp values, positive slope):', result2);

// Test case 3: Timestamp values (negative slope)
const data3 = [[1640995200000, 3], [1640995200001, 2], [1640995200002, 1], [1640995200003, 0]];
const result3 = linearRegression(data3);
console.log('Test 3 (Timestamp values, negative slope):', result3);

// Test case 4: Timestamp values with small differences
const data4 = [[1640995200000, 0], [1640995200001, 1], [1640995200002, 2], [1640995200003, 3]];
const result4 = linearRegression(data4);
console.log('Test 4 (Timestamp values, small differences):', result4);

// Test case 5: Timestamp values with large differences
const data5 = [[1640995200000, 0], [1640995200005, 1], [1640995200010, 2], [1640995200015, 3]];
const result5 = linearRegression(data5);
console.log('Test 5 (Timestamp values, large differences):', result5);

// Test case 6: Timestamp values with very large differences
const data6 = [[1640995200000, 0], [16409952000000, 1], [164099520000000, 2], [1640995200000000, 3]];
const result6 = linearRegression(data6);
console.log('Test 6 (Timestamp values, very large differences):', result6);