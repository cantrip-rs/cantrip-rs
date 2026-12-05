use cantrip_api::*;
use cantrip_mechanics::{effects, lands, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "Whenever this creature or another creature dies" (CR 700.4, 603.10a): any creature, whoever controlled it, tokens too, and
    // Cordial Vampire itself, looked back on as it last was on the battlefield - so creatures dying beside it each trigger it, once
    // apiece (the rulings). "... put a +1/+1 counter on each Vampire you control" (CR 122.1, 608.2h): the permanents with the
    // subtype that the ability's controller controls as it resolves, all at once, "Vampire" read through the words of its text
    // (CR 612.2) - as it last was, if it has died. A Vampire that died beside the creature is gone and gets none (the ruling).
    abilities: &[triggered(
        triggers::THIS_OR_ANOTHER_CREATURE_DIES,
        effects::plus_one_counter_on_each_of_subtype_you_control::<{ lands::sub(Subtype::Vampire) }>,
        "Whenever this creature or another creature dies, put a +1/+1 counter on each Vampire you control.",
    )],
    ..oracle::CORDIAL_VAMPIRE
};
