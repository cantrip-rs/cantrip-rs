use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// "Whenever you cast an instant or sorcery spell, this token deals 1 damage to any target." The blue and red Demon Horror
/// tokens named Blue Horror that Pink Horror's Split makes.
pub static BLUE_HORROR: CardDef = CardDef {
    name: "Blue Horror",
    colors: Some(ColorSet(ColorSet::of(Color::Blue).0 | ColorSet::of(Color::Red).0)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(2),
    toughness: Some(2),
    abilities: &[triggered(
        triggers::INSTANT_OR_SORCERY_YOU_CAST,
        effects::damage_first_target::<1>,
        "Whenever you cast an instant or sorcery spell, this token deals 1 damage to any target.",
    )
    .targets(&[targets::ANY])],
    text: "Whenever you cast an instant or sorcery spell, this token deals 1 damage to any target.",
    // Named by its text, not by its subtypes, so the name is written here rather than derived from them (CR 111.4).
    subtypes: SubtypeSet::of(&[Subtype::Demon, Subtype::Horror]),
    ..token!()
};

/// Split: "When this creature dies, create two 2/2 blue and red Demon Horror creature tokens named Blue Horror." Their
/// controller is the one Pink Horror had as it died.
fn create_two_blue_horrors(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &BLUE_HORROR, 2)?;
    Ok(())
}

/// Coruscating Flames: "Whenever you cast an instant or sorcery spell, this creature deals 2 damage to any target." Split:
/// "When this creature dies, create two 2/2 blue and red Demon Horror creature tokens named Blue Horror with "Whenever you cast
/// an instant or sorcery spell, this token deals 1 damage to any target."" Each spell you cast triggers Coruscating Flames once.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::INSTANT_OR_SORCERY_YOU_CAST,
            effects::damage_first_target::<2>,
            "Coruscating Flames — Whenever you cast an instant or sorcery spell, this creature deals 2 damage to any target.",
        )
        .targets(&[targets::ANY]),
        triggered(
            triggers::THIS_DIES,
            create_two_blue_horrors,
            "Split — When this creature dies, create two 2/2 blue and red Demon Horror creature tokens named Blue Horror with \"Whenever you cast an instant or sorcery spell, this token deals 1 damage to any target.\"",
        ),
    ],
    ..oracle::PINK_HORROR
};

pub static EXTRA: &[&CardDef] = &[&BLUE_HORROR];
