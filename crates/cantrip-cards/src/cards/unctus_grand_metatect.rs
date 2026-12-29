use cantrip_api::*;
use cantrip_mechanics::{effects, statics, targets, triggers};
use cantrip_oracle as oracle;

/// "Until end of turn, target creature you control becomes a blue artifact in addition to its other colors and types." (CR 105.3,
/// 205.1b, 611.2a): the color is read through the text (CR 612.2).
fn becomes_a_blue_artifact(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let blue = g.words(item.object).color(Color::Blue);
    instruction(g, |g| {
        g.add_effect(item.object, creature, EffectKind::AddTypes(TypeSet::of(&[CardType::Artifact])), Duration::EndOfTurn);
        g.add_effect(item.object, creature, EffectKind::AddColors(ColorSet::of(blue)), Duration::EndOfTurn);
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(
            Layer::Ability,
            statics::other_creatures_of_color_you_control::<{ Color::Blue as u8 }>,
            statics::has_delayed_ability::<0>,
            "Other blue creatures you control have \"Whenever this creature becomes tapped, draw a card, then discard a card.\"",
        ),
        static_ability(
            Layer::PtModify,
            statics::other_artifact_creatures_you_control,
            statics::plus_pt::<1, 1>,
            "Other artifact creatures you control get +1/+1.",
        ),
    ],
    abilities: &[ability(
        cost("{U/P}"),
        becomes_a_blue_artifact,
        "{U/P}: Until end of turn, target creature you control becomes a blue artifact in addition to its other colors and types. Activate only as a sorcery.",
    )
    .targets(&[targets::CREATURE_YOU_CONTROL])
    .sorcery_speed()],
    delayed: &[triggered(triggers::THIS_BECOMES_TAPPED, effects::loot, "Whenever this creature becomes tapped, draw a card, then discard a card.")],
    ..oracle::UNCTUS_GRAND_METATECT
};
