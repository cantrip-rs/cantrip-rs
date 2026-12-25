use cantrip_api::*;
use cantrip_mechanics::combat::all_creatures_block_if_able;
use cantrip_oracle as oracle;

/// "All creatures block each combat if able" and "The attacking player chooses how each creature blocks each combat" (CR 509.1c, 101.1):
/// the attacking player declares the blocks, and must have as many creatures block as the restrictions allow.
pub static CARD: CardDef = CardDef { blocks_each_combat: &[all_creatures_block_if_able], attacking_player_chooses_blocks: true, ..oracle::INVASION_PLANS };
