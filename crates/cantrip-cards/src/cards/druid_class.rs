use cantrip_api::*;
use cantrip_mechanics::{class, effects, lands, targets, triggers};
use cantrip_oracle as oracle;

const BECOMES_A_CREATURE: &str = "When this Class becomes level 3, target land you control becomes a creature with haste and \"This creature's power and toughness are each equal to the number of lands you control.\" It's still a land.";

/// "Target land you control becomes a creature with haste and 'This creature's power and toughness are each equal to the number
/// of lands you control.' It's still a land." (CR 205.1b, 613.1d, 613.1f, 613.4b): no duration, so it lasts as long as the game
/// (CR 611.2a), on that object only (CR 400.7). The granted ability is its own, not a characteristic-defining one (CR 604.3a), and
/// counts its controller's lands.
fn animate_the_land(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(land) = targets::object(g, item, 0) else { return Ok(()) };
    let this = g.card_id(&CARD);
    instruction(g, |g| {
        g.add_effect(item.object, land, EffectKind::AddTypes(TypeSet::of(&[CardType::Creature])), Duration::Indefinite);
        g.add_effect(item.object, land, EffectKind::AddKeywords(Keywords::of(&[Keyword::Haste])), Duration::Indefinite);
        g.add_effect(item.object, land, EffectKind::AddAbility(AbilityRef::delayed(this, 0)), Duration::Indefinite);
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::LANDFALL,
            |g, item| effects::gain_life(g, item, 1),
            "Landfall \u{2014} Whenever a land you control enters, you gain 1 life.",
        ),
        class::level_two("{2}{G}", "{2}{G}: Level 2"),
        class::level_three("{4}{G}", "{4}{G}: Level 3"),
        triggered(class::BECOMES_LEVEL_THREE, animate_the_land, BECOMES_A_CREATURE).targets(&[targets::LAND_YOU_CONTROL]),
    ],
    play_rules: &[PlayRule::While(class::level_at_least::<2>, &[PlayRule::ExtraLandPlays(1)])],
    delayed: &[granted_static(Layer::PtSet, lands::power_and_toughness_are_lands_you_control, "This creature's power and toughness are each equal to the number of lands you control.")],
    ..oracle::DRUID_CLASS
};
