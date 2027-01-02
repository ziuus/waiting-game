import assert from 'node:assert/strict';
import fs from 'node:fs';
import test from 'node:test';

const source = fs.readFileSync(new URL('../src/games/snake.js', import.meta.url), 'utf8');
const moduleUrl = 'data:text/javascript;base64,' + Buffer.from(source).toString('base64');
const { default: SnakeGame } = await import(moduleUrl);

const point = (x, y) => ({ x, y });
const config = {
    difficulty: { initialSpeed: 7, obstacleGap: 260 },
    activeTheme: { player: '#fff', obstacle: '#f00' }
};

function fixture(cols = 8, rows = 8) {
    globalThis.window = { innerWidth: 800, innerHeight: 480 };
    const game = new SnakeGame({}, {}, config);
    game.cols = cols;
    game.rows = rows;
    game.snake = [point(2, 2), point(2, 3), point(3, 3), point(3, 2)];
    game.direction = point(0, -1);
    game.nextDirection = point(0, -1);
    game.obstacles = [];
    game.food = point(5, 5);
    game.score = 0;
    game.isGameOver = false;
    return game;
}

function withRandom(value, action) {
    const original = Math.random;
    Math.random = () => value;
    try { action(); } finally { Math.random = original; }
}

test('moving into the old tail is a legal non-growing step', () => {
    const game = fixture();
    game.onInput('ArrowRight');
    game.step();
    assert.equal(game.isGameOver, false);
    assert.deepEqual(game.snake, [point(3, 2), point(2, 2), point(2, 3), point(3, 3)]);
    assert.equal(game.score, 0);
});

test('a growing snake still cannot move into its own tail', () => {
    const game = fixture();
    game.food = point(3, 2); // Deliberately invalid preexisting food; never allow overlapping body.
    game.onInput('ArrowRight');
    game.step();
    assert.equal(game.isGameOver, true);
    assert.equal(game.snake.length, 4);
});

test('real food grows the snake and picks another empty cell', () => {
    const game = fixture();
    game.food = point(2, 1);
    withRandom(0, () => game.step());
    assert.equal(game.isGameOver, false);
    assert.equal(game.score, 1);
    assert.equal(game.snake.length, 5);
    assert.deepEqual(game.snake[0], point(2, 1));
    assert.equal(game.isOccupied(game.food), false);
});

test('food never lands on the repeated random cell occupied by the snake', () => {
    const game = fixture();
    withRandom(0, () => game.spawnFood());
    assert.equal(game.isOccupied(game.food), false);
    assert.ok(game.food.x >= 2 && game.food.x < game.cols - 2);
    assert.ok(game.food.y >= 2 && game.food.y < game.rows - 2);
});

test('an occupied interior falls back to a free playable border cell', () => {
    const game = fixture(5, 5);
    game.obstacles = [];
    withRandom(0, () => game.spawnFood());
    assert.equal(game.isOccupied(game.food), false);
    assert.ok(game.food.x < 2 || game.food.x >= 3 || game.food.y < 2 || game.food.y >= 3);
});

test('a board without free cells ends cleanly and has no food to draw', () => {
    const game = fixture(3, 3);
    game.snake = Array.from({ length: 9 }, (_, i) => point(i % 3, Math.floor(i / 3)));
    withRandom(0, () => game.spawnFood());
    assert.equal(game.isGameOver, true);
    assert.equal(game.food, null);
    // Empty ctx intentionally: the no-food branch must not issue draw calls.
    assert.doesNotThrow(() => game.drawFood());
});

test('normal random selection prefers free interior cells', () => {
    const game = fixture();
    game.snake = [point(0, 0), point(0, 1), point(0, 2), point(0, 3)];
    withRandom(0.7, () => game.spawnFood());
    assert.equal(game.isOccupied(game.food), false);
    assert.ok(game.food.x >= 2 && game.food.x < game.cols - 2);
    assert.ok(game.food.y >= 2 && game.food.y < game.rows - 2);
});

test('walls, obstacles, and non-tail body collisions still end the game', () => {
    const wall = fixture();
    wall.snake[0] = point(2, 0);
    wall.step();
    assert.equal(wall.isGameOver, true);

    const obstacle = fixture();
    obstacle.obstacles = [point(2, 1)];
    obstacle.step();
    assert.equal(obstacle.isGameOver, true);

    const body = fixture();
    body.snake[1] = point(2, 1);
    body.step();
    assert.equal(body.isGameOver, true);
});
