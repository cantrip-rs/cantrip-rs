use cantrip_api::*;
use cantrip_mechanics::{effects, lands, statics, triggers};
use cantrip_oracle as oracle;

/// "All Slivers have \"Whenever this permanent becomes the target of a spell an opponent controls, you may draw a card.\"" (CR
/// 613.1f): every Sliver on the battlefield, either player's, has the granted ability; "this permanent" is that Sliver.
pub static CARD: CardDef = CardDef {
    delayed: &[triggered(
        when(EventMask::BECAME_TARGET, triggers::this_targeted_by_an_opponents_spell),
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
