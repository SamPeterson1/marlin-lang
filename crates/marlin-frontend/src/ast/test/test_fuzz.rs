// =============================================================================
// Copyright (C) 2027 Sam Peterson
// Licensed under the GNU General Public License v3.0; see LICENSE.
//
// Description:
// Fuzz test for the whole parser: turns random programs into tokens, and checks that they parse back to the
// same AST. The `random` and `into_tokens` of each node are next to its parser.
// =============================================================================

// -----------------------------------------------------------------------------
// Macros
// -----------------------------------------------------------------------------

// -----------------------------------------------------------------------------
// Modules
// -----------------------------------------------------------------------------

// -----------------------------------------------------------------------------
// Imports
// -----------------------------------------------------------------------------

use rand::SeedableRng;
use rand::rngs::StdRng;

use crate::ast::Program;
use crate::ast::test_utils::parse_tokens;
use crate::lexer::ZERO_SPAN;

// -----------------------------------------------------------------------------
// Types
// -----------------------------------------------------------------------------

// -----------------------------------------------------------------------------
// Traits
// -----------------------------------------------------------------------------

// -----------------------------------------------------------------------------
// Impls
// -----------------------------------------------------------------------------

/// How many programs to try.
const ITERATIONS: u64 = 2_000;

/// The most levels that the expressions in a program nest.
const MAX_DEPTH: u32 = 4;

/// Checks that random programs parse back to the same AST.
///
/// A failure gives the seed of the run. To repeat it, set `seed` to that number.
#[test]
fn test_fuzz() {
    let seed: u64 = rand::random();
    let mut rng = StdRng::seed_from_u64(seed);

    for _ in 0..ITERATIONS {
        let program = Program::random(&mut rng, MAX_DEPTH);
        let mut tokens = vec![];
        program.clone().into_tokens(&mut tokens);

        // the generated nodes all have `ZERO_SPAN`, so give it to every token too
        let spanned: Vec<_> = tokens
            .into_iter()
            .map(|token| (token, ZERO_SPAN))
            .collect();

        match parse_tokens(Program::parser(), spanned.iter().cloned()) {
            Ok(parsed) => assert!(parsed == program, "seed {seed}: parsed to a different AST"),
            Err(_) => panic!("seed {seed}: didn't parse"),
        }
    }
}

// -----------------------------------------------------------------------------
// Tests
// -----------------------------------------------------------------------------
