use cantrip_api::*;
use cantrip_mechanics::{effects, targets, training};
use cantrip_oracle as oracle;

/// "Vikya, Scorching Stalwart deals damage equal to its power to any target. If excess damage was dealt to a creature this way,
/// draw a card." Its power as the ability resolves, or as it last existed if it has left (CR 608.2h). The excess (CR 120.10)
/// counts where the damage really went after any redirection, and only on a creature: a planeswalker's or a battle's draws nothing.
fn burn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let power = g.chars(item.object).power.unwrap_or(0).max(0) as u32;
    if let Some(DamageResult { target: Target::Object(hurt), excess: 1.., .. }) = g.damage_result(item.object, item.target(0), power)
        && g.chars(hurt).is(CardType::Creature)
    {
        g.end_sentence();
        effects::draw(g, item, 1)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        training::TRIGGER,
        ability(
            cost("{4}{R}, {Q}").and(discard_cards(1)),
            burn,
            "{4}{R}, {Q}, Discard a card: Vikya, Scorching Stalwart deals damage equal to its power to any target. If excess damage was dealt to a creature this way, draw a card.",
        )
        .targets(&[targets::ANY]),
    ],
    ..oracle::VIKYA_SCORCHING_STALWART
};
