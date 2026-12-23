use cantrip_api::*;
use cantrip_mechanics::replacements::EXILE_INSTEAD_OF_GRAVEYARD;
use cantrip_mechanics::statics::{grant_delayed_ability, your_creatures};
use cantrip_mechanics::triggers::ward;
use cantrip_mechanics::disturb;
use cantrip_oracle as oracle;

const WARD: &str = "Ward {1} (Whenever this creature becomes the target of a spell or ability an opponent controls, counter it unless that player pays {1}.)";

/// "Each creature you control has ward {1}." One static ability in layer 6 (CR 613.1f, 702.21): each creature the controller
/// controls gets a ward ability of its own (CR 113.2c, `grant_delayed_ability`). The reminder text is the ward keyword's.
pub static BACK: CardDef = CardDef {
    delayed: &[ward::<1>(WARD)],
    statics: &[static_ability(Layer::Ability, your_creatures, grant_delayed_ability, "Each creature you control has ward {1}.")],
    replacements: &[EXILE_INSTEAD_OF_GRAVEYARD],
    ..oracle::CHAPEL_SHIELDGEIST
};

pub static CARD: CardDef = CardDef {
    abilities: &[ward::<1>(WARD)],
    ways: &[disturb::way(cost("{3}{W}"), "Disturb {3}{W}")],
    back: Some(&BACK),
    ..oracle::CHAPLAIN_OF_ALMS
};
