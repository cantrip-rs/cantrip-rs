use cantrip_api::*;
use cantrip_mechanics::modified::itself_while_modified;
use cantrip_mechanics::statics::have_flying;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggers::ward::<2>("Ward {2} (Whenever this creature becomes the target of a spell or ability an opponent controls, counter it unless that player pays {2}.)")],
    statics: &[static_ability(
        Layer::Ability,
        itself_while_modified,
        have_flying,
        "This creature has flying as long as it's modified. (Equipment, Auras you control, and counters are modifications.)",
    )],
    ..oracle::SKYWARD_SPIDER
};
