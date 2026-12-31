use cantrip_api::*;
use cantrip_mechanics::{hand, targets, tokens};
use cantrip_oracle as oracle;

/// "Target opponent reveals their hand. You choose a nonland card from it. That player discards that card. Create a
/// tapped Powerstone token." (CR 701.9a, CR 111.10h) The discard is done first, as the spell resolves; the Powerstone is
/// made tapped after it.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    hand::target_opponent_discards_chosen_nonland(g, item)?;
    g.end_sentence();
    tokens::create_tapped_powerstone(g, item.controller)
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::OPPONENT], effect), ..oracle::GIXS_CARESS };

pub static EXTRA: &[&CardDef] = &[&tokens::POWERSTONE];
