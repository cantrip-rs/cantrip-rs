use cantrip_api::*;
use cantrip_mechanics::{attach::attached_object, cumulative_upkeep, cumulative_upkeep::Payment, statics, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    statics: &[static_ability(Layer::Ability, attached_object, statics::grant_delayed_ability, "Enchanted creature has \"Cumulative upkeep {1}.\" (At the beginning of its controller's upkeep, that player puts an age counter on it, then sacrifices it unless they pay its upkeep cost for each age counter on it.)")],
    // The creature's own ability (CR 113.6, 702.24a): it gets the counters and its controller pays.
    delayed: &[cumulative_upkeep!(Payment::Mana(mana("{1}")), "Cumulative upkeep {1}")],
    ..oracle::MANA_CHAINS
};
