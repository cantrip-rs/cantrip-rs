use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "When you roll a natural 20" (CR 706.2, 706.6): a die its owner rolls whose face, before any modifier, shows 20. An ignored
/// roll was never made, and a die rerolled is rolled anew.
fn you_roll_a_natural_20(_: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::DieRolled { player, natural: 20, .. } if *player == me.controller => Fired::PLAIN,
        _ => None,
    }
}

/// "Target creature gains double strike until end of turn." (CR 702.4) "When you roll a natural 20, return this card from your
/// graveyard to your hand." (CR 113.6m): the trigger functions only in the graveyard.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effects::target_gains_double_strike),
    abilities: &[triggered(
        when_asked(EventMask::DIE_ROLLED, you_roll_a_natural_20),
        effects::return_this_to_hand,
        "When you roll a natural 20, return this card from your graveyard to your hand.",
    )
    .functions_in(IN_A_GRAVEYARD)],
    ..oracle::CRITICAL_HIT
};
