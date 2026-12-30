use cantrip_api::*;
use cantrip_mechanics::modified::itself_while_modified;
use cantrip_mechanics::persist;
use cantrip_mechanics::statics::have_flying;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(
        Layer::Ability,
        itself_while_modified,
        have_flying,
        "This creature has flying as long as it's modified. (Equipment, Auras you control, and counters are modifications.)",
    ),
    ],
    abilities: &[
        persist::trigger("Persist (When this creature dies, if it had no -1/-1 counters on it, return it to the battlefield under its owner's control with a -1/-1 counter on it.)"),
    ],
    ..oracle::OBSTINATE_GARGOYLE
};
