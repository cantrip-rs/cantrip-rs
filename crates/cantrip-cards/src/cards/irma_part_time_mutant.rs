use cantrip_api::*;
use cantrip_mechanics::{copy, effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Irma becomes a copy of up to one other target creature you control, except her name is Irma, Part-Time Mutant and she has this
/// ability. Then put a +1/+1 counter on her" (CR 707.9a-b, 608.2c): the copy lasts (CR 611.2a), and the counter comes with no
/// target as well. A target that is no longer legal takes the whole ability with it (CR 608.2b).
fn become_a_copy_then_grow(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let exception = |copied: Copiable| copied.named("Irma, Part-Time Mutant").with_ability(item.ability);
    copy::this_becomes_a_copy_of_target(g, item, exception, Duration::Indefinite)?;
    effects::plus_one_counter_on_this(g, item)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::BEGINNING_OF_YOUR_COMBAT,
        become_a_copy_then_grow,
        "At the beginning of combat on your turn, Irma becomes a copy of up to one other target creature you control, except her name is Irma, Part-Time Mutant and she has this ability. Then put a +1/+1 counter on her.",
    )
    .targets(&[targets::OTHER_CREATURE_YOU_CONTROL.optional()])],
    ..oracle::IRMA_PART_TIME_MUTANT
};
