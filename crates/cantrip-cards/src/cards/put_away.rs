use cantrip_api::*;
use cantrip_mechanics::{effects, library, targets};
use cantrip_oracle as oracle;

/// "Counter target spell. You may shuffle up to one target card from your graveyard into your library." (CR 701.6a, 701.24): each target
/// is judged on its own as this resolves (CR 608.2b), and the shuffle is offered also when the spell can't be countered (the
/// rulings).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::counter_first_target(g, item)?;
    g.end_sentence();
    library::may_shuffle_targets_into_your_library(g, item, 1)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::SPELL, up_to_one(targets::any_card_in_your_graveyard)], effect),
    ..oracle::PUT_AWAY
};
