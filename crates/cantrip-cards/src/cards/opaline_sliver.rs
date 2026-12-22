use cantrip_api::*;
use cantrip_mechanics::{effects, lands, statics};
use cantrip_oracle as oracle;

/// "Whenever this permanent becomes the target of a spell an opponent controls" (CR 115.1, 603.2c): a spell only, not an
/// ability (`Event::BecameTarget` with `ability` clear), and only one an opponent of this permanent's controller controls.
fn spell_an_opponent_controls_targets_this(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::BecameTarget { target: Target::Object(t), controller, ability: false, .. }
            if *t == source && q.state().opponents(q.controller(source)).any(|p| p == *controller) =>
        {
            Fired::PLAIN
        }
        _ => None,
    }
}

/// "All Slivers have \"Whenever this permanent becomes the target of a spell an opponent controls, you may draw a card.\"" (CR
/// 613.1f): every Sliver on the battlefield, either player's, has the granted ability; "this permanent" is that Sliver.
pub static CARD: CardDef = CardDef {
    delayed: &[triggered(
        when(EventMask::BECAME_TARGET, spell_an_opponent_controls_targets_this),
        effects::may_draw_a_card,
        "Whenever this permanent becomes the target of a spell an opponent controls, you may draw a card.",
    )],
    statics: &[static_ability(
        Layer::Ability,
        statics::all_of_subtype::<{ lands::sub(Subtype::Sliver) }>,
        statics::grant_delayed_ability,
        "All Slivers have \"Whenever this permanent becomes the target of a spell an opponent controls, you may draw a card.\"",
    )],
    ..oracle::OPALINE_SLIVER
};
