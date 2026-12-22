use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::targets::filters;
use cantrip_oracle as oracle;

/// "{S}: This creature gains haste until end of turn." (CR 611.2a, 702.10): one continuous effect from this creature, paid with a
/// snow mana (CR 107.4h).
/// "Sacrifice a creature: Add {R}." (CR 605.1a, 118.12): a mana ability whose sacrifice is a cost of the activation; the creature
/// sacrificed may be this one.
pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{S}"), |g, item| effects::this_gains_until_end_of_turn(g, item, Keyword::Haste), "{S}: This creature gains haste until end of turn. ({S} can be paid with one mana from a snow source.)"),
        mana_ability(Cost::sacrifice(1, filters::creature), add(Mana::R), "Sacrifice a creature: Add {R}."),
    ],
    ..oracle::THERMOPOD
};
