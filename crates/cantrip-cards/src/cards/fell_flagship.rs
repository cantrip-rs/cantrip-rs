use cantrip_api::*;
use cantrip_mechanics::crew::crew;
use cantrip_mechanics::{effects, lands, statics, triggers};
use cantrip_oracle as oracle;

/// "Pirates you control get +1/+0" (CR 613.4c): each of them, this Vehicle too if it is a Pirate. "Whenever this Vehicle deals combat damage to
/// a player, that player discards a card" (CR 510.2, 701.9). Crew 3 (CR 702.122a).
pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::PtModify,
        statics::your_of_subtype::<{ lands::sub(Subtype::Pirate) }>,
        statics::plus_pt::<1, 0>,
        "Pirates you control get +1/+0.",
    )],
    abilities: &[
        triggered(
            triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
            effects::that_player_discards_a_card,
            "Whenever this Vehicle deals combat damage to a player, that player discards a card.",
        ),
        crew(3, "Crew 3 (Tap any number of creatures you control with total power 3 or more: This Vehicle becomes an artifact creature until end of turn.)"),
    ],
    ..oracle::FELL_FLAGSHIP
};
