# Carlsim in Marlin

A Marlin version of [Carlsim 1](https://github.com/SamPeterson1/carlsim), a chess engine written in C. It is all in one
file, [`carlsim.mar`](carlsim.mar).

## Running it

From the root directory of the repository:

```sh
mkdir -p build
cargo run --release -p marlinc -- carlsim/carlsim.mar
```

Then run it from the same directory, which has the opening book that it looks for, `Book/Book.txt`:

```sh
./build/output
```

`marlinc` does not optimize. This makes the engine about 4 times faster:

```sh
opt -O3 -mtriple=x86_64-pc-linux-gnu \
    --data-layout="e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128" \
    build/output.ll -S -o build/optimized.ll
llc -O3 -relocation-model=pic build/optimized.ll -o build/optimized.s
gcc build/optimized.s -o build/carlsim
```

The data layout is required: `marlinc` does not write one, and `opt` and `llc` then disagree about the size of structs.

## Commands

| Command | |
| --- | --- |
| `move e2e4 e7e5` | Plays moves. A promotion is `e7e8=Q` |
| `san e4 e5 Nf3` | Plays moves in algebraic notation |
| `ai [depth]` | Plays the engine's move, from the book or a search (depth 6 by default) |
| `book` | Plays the book's move |
| `undo` | Takes back the last move, once |
| `board [info]`, `flip` | Prints the board, or turns it around |
| `moves`, `pseudo` | Lists the legal moves, or counts the pseudo-legal ones |
| `load "<FEN>"`, `position` | Loads or prints a position. The quotes are needed |
| `eval`, `mate`, `key` | Prints the evaluation, the mate status (1 is stalemate, 2 is checkmate) or the Zobrist key |
| `perft <depth>` | Counts positions |
| `pgn <file>...` | Adds the moves of games to `Book/Book.txt`, which must exist |
| `quit` | |

## Playing against other engines

The engine speaks enough [UCI](https://www.chessprogramming.org/UCI) to play in a chess GUI or a match runner. Use the
optimized build, and set the working directory to the one that has `Book/Book.txt`. For example, with
[cutechess](https://github.com/cutechess/cutechess), from the root directory of the repository:

```sh
cutechess-cli -engine name=Carlsim cmd=build/carlsim dir=. -engine name=Stockfish cmd=stockfish \
    "option.Skill Level=0" -each proto=uci tc=60+0.5 -games 10 -pgnout games.pgn
```

It supports `uci`, `isready`, `ucinewgame`, `setoption name OwnBook value <true|false>`, `position`, `quit`, and `go` with
`depth`, `movetime`, or `wtime`, `btime`, `winc`, `binc` and `movestogo`. Without any of them, `go` searches to depth 6.

The engine can't read input while it searches, so `stop` has no effect, `go infinite` searches to depth 6, and there is no
pondering.

## Encodings

Marlin has no comments or constants, so these are written as numbers in the source.

- Pieces: pawn 0, knight 2, bishop 4, rook 6, queen 8, king 10, plus 1 if black. An empty square is 255.
- Squares: a1 is 0, b1 is 1, h8 is 63.
- Moves: origin in bits 0–5, destination in bits 6–11, and a kind: `0x2000` and `0x3000` castle kingside and queenside,
  `0x5000` is en passant, `0x8000` to `0xB000` promote to a knight, bishop, rook or queen.
- `game_state`: castling rights in bits 0–3 (white queenside, white kingside, black queenside, black kingside), en passant
  file plus 1 in bits 4–7, black to move in bit 8, halfmove clock from bit 9.
- `square_values`: the kind of piece, then 1 for white and 0 for black, then the square.
- Directions: 0 is north, then clockwise to 7. 8 is none.
- Move generation: 0 is all moves, 1 captures, 2 quiet moves.
- Transposition table entries: 0 is exact, 1 an upper bound, 2 a lower bound.

## Differences from the C version

Fixed:

- Taking back a move restored the game state before hashing it out, so the Zobrist key was wrong afterwards.
- A missing comma in the black rooks' square table shifted it by one square.
- Clearing an empty square wrote outside of the piece bitboards.
- The halfmove clock of a FEN was read from a string without an end.
- `undo` did nothing.
- A search could return an old move if the position was already in the transposition table.
- `Qh4e1`, `Qh7#` and `exd8=Q` were not understood in algebraic notation.
- The en passant square was printed on the wrong rank.
- `evaluate` used white's square tables for black and black's for white, added black's king square value instead of
  subtracting it, and had the wrong sign when black was checkmated.
- Book moves are only played if they are legal, and `ai` no longer crashes when the game is over.

- Transposition table bounds were used as if they were exact.
- The halfmove clock did not start again after a pawn move.

Added: the search sees draws by repetition and by the 50-move rule. A position that occurs for the second time already
counts as a draw.

Kept: Zobrist keys only have 31 bits. `Book.txt` depends on them.

Marlin has no clock or directory listing, so times come from `/proc/uptime`, in steps of 10 ms, and `pgn` takes files and
not a directory.
