# Rust Sudoku Solver 🦀

![I should write a Sudoku solver](https://t-dillon.github.io/tdoku/i-should-write-a-sudoku-solver.png)
<br>
<sub>Image credit: [t-dillon.github.io/tdoku](https://t-dillon.github.io/tdoku/)</sub>


This is my **first ever Rust project**, written completely with my own sweat and blood.  
Written in pure Rust, as a way to kickstart my Rust learning journey, a milestone project that helped me understand ownership, borrowing, and lifetimes better.
After hours of arguing with the compiler and digging into the borrow checker docs, I finally managed to rewrite the **Sudoku solving algorithm**.  

The implementation uses the classic **backtracking algorithm** to solve Sudoku puzzles, (labelled as LeetCode - [Hard problem](https://leetcode.com/problems/sudoku-solver/).)

---

## Future Work
- Optimize the algorithm:
  - Use **candidates** instead of brute force.
  - Start with cells that have the **least number of candidates**.
  - Update candidate sets after a successful propagation.
  - Dancing link algorithm.
  - Constraint propagation
- Deploy this solver as a **binary service**.
Finally,
- Generate 5M puzzles and solve them 😊  - https://norvig.com/sudoku.html


Thank you **[@MusabZamann](https://github.com/MusabZamann)** for the motivation and maa, the sudoku addict, for the inspiration.  
