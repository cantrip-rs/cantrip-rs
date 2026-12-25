use cantrip_api::*;
use cantrip_mechanics::{attach::attached_object, cumulative_upkeep, cumulative_upkeep::Payment, effects, statics, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::creature_of_color::<{ Color::Black as u8 }>()),
    abilities: &[triggered(triggers::ATTACHED_CREATURE_DIES_ABOUT_IT, effects::lose_life_subject_controller::<2>, "When enchanted creature dies, its controller loses 2 life.")],
    statics: &[static_ability(Layer::Ability, attached_object, statics::grant_delayed_ability, "Enchanted creature has \"Cumulative upkeep—Pay 1 life.\" (At the beginning of its controller's upkeep, that player puts an age counter on it, then sacrifices it unless they pay its upkeep cost for each age counter on it.)")],
    // The creature's own ability (CR 113.6, 702.24a): it gets the counters and its controller pays.
    delayed: &[cumulative_upkeep!(Payment::Life(1), "Cumulative upkeep—Pay 1 life.")],
    ..oracle::DECOMPOSITION
};
