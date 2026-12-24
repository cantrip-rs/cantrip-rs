use cantrip_api::*;
use cantrip_mechanics::{effects, lands, statics, targets, triggers};
use cantrip_oracle as oracle;

/// "if you control a Desert or there is a Desert card in your graveyard" (CR 603.4): an intervening "if", checked as the ability
/// triggers and again as it resolves. A Desert card in the graveyard is any card with the Desert subtype there; the battlefield half
/// is the Desert you control, whatever its controller's other permanents are.
fn you_control_a_desert_or_desert_in_graveyard(q: &dyn Query, asker: &Asker) -> bool {
    statics::you_control_a::<{ lands::sub(Subtype::Desert) }>(q, asker)
        || q.state().graveyard_cards(asker.controller).any(|id| q.chars(id).has_subtype(Subtype::Desert))
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_ATTACKS, effects::first_target_cant_block_this_turn, "Whenever this creature attacks, if you control a Desert or there is a Desert card in your graveyard, target creature can't block this turn.")
        .targets(&[targets::CREATURE])
        .condition(you_control_a_desert_or_desert_in_graveyard)],
    ..oracle::GILDED_CERODON
};
