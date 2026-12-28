use cantrip_api::*;
use cantrip_mechanics::{effects, history, pump, triggers};
use cantrip_oracle as oracle;

/// "Choose one that hasn't been chosen" (CR 700.2, 603.3c): the modes this Henrika has chosen before, read from the event history.
static HENRIKA: ModalDef = modes(&[
    mode(effects::each_player_sacrifices_creatures::<1>, "Each player sacrifices a creature of their choice."),
    mode(effects::draw_a_card_and_lose_1_life, "You draw a card and you lose 1 life."),
    mode(effects::transform_self, "Transform Henrika."),
])
.allowed(history::mode_not_chosen_before);

/// "Each creature you control with flying, deathtouch, and/or lifelink gets +1/+0 until end of turn." (CR 611.2c): once each,
/// however many of the three it has as the ability resolves.
fn each_with_any_of_the_three_gets_1_power(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures: Vec<ObjectId> = g
        .permanents_of(item.controller)
        .into_iter()
        .filter(|&id| {
            let chars = g.chars(id);
            chars.is(CardType::Creature) && [Keyword::Flying, Keyword::Deathtouch, Keyword::Lifelink].into_iter().any(|k| chars.keywords.has(k))
        })
        .collect();
    g.one_instruction(&mut |g| {
        for &creature in &creatures {
            pump(g, item.object, creature, 1, 0);
        }
        Ok(())
    })
}

pub static BACK: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}{B}{B}"),
        each_with_any_of_the_three_gets_1_power,
        "{1}{B}{B}: Each creature you control with flying, deathtouch, and/or lifelink gets +1/+0 until end of turn.",
    )],
    ..oracle::HENRIKA_INFERNAL_SEER
};

pub static CARD: CardDef = CardDef {
    abilities: &[modal_triggered(
        triggers::BEGINNING_OF_YOUR_COMBAT,
        &HENRIKA,
        "At the beginning of combat on your turn, choose one that hasn't been chosen \u{2014} each player sacrifices a creature of their choice; or you draw a card and you lose 1 life; or transform Henrika.",
    )],
    back: Some(&BACK),
    ..oracle::HENRIKA_DOMNATHI
};
