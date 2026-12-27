let a = [1, 2, 3];
let b = [10, 20, 30];

let result = a.zip(b, |x, y| x + y);
result = a.zip(b, |x, y, i| x + y + i);
result = zip(a, b, |x, y| x + y);
