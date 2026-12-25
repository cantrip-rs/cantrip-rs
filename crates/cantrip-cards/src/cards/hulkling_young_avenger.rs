use cantrip_api::*;
use cantrip_mechanics::{copy, targets, triggers};
use cantrip_oracle as oracle;

/// "Except his name is Hulkling, Young Avenger, he's 4/4, and he has flying and this ability" (CR 707.9a-b). He is legendary only if
/// the creature is. With no target, or one no longer legal, he stays as he is.
fn become_a_copy(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let exception = |copied: Copiable| copied.named("Hulkling, Young Avenger").sized(4, 4).with_keyword(Keyword::Flying).with_ability(item.ability);
    copy::this_becomes_a_copy_of_target(g, item, exception, Duration::EndOfTurn)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::NONCREATURE_SPELL_YOU_CAST,
        become_a_copy,
        "Whenever you cast a noncreature spell, Hulkling becomes a copy of up to one other target creature until end of turn, except his name is Hulkling, Young Avenger, he's 4/4, and he has flying and this ability.",
    )
    .targets(&[targets::OTHER_CREATURE.optional()])],
    ..oracle::HULKLING_YOUNG_AVENGER
};
