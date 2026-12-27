use cantrip_api::*;
use cantrip_mechanics::{effects, history, targets, tokens};
use cantrip_oracle as oracle;

/// "Target opponent discards two cards. Raid — If you attacked this turn, create a Treasure token." The raid check is made as the
/// spell resolves (CR 608.2c), not when it was cast: any creature you attacked with earlier this turn counts (CR 508.1a).
fn opponent_discards_two_then_raid_treasure(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::target_player_discards::<2>(g, item)?;
    if history::creatures_attacked_with(g, item.controller) > 0 {
        tokens::create_a_treasure(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::OPPONENT], opponent_discards_two_then_raid_treasure),
    ..oracle::HEARTLESS_PILLAGE
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
