// works like java.util.Random: randNum.nextInt(5) gives 0 - 4
const randNum = { nextInt: n => Math.floor(Math.random() * n) };
const sleep = ms => new Promise(r => setTimeout(r, ms));
