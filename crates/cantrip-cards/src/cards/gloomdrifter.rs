use cantrip_api::*;
use cantrip_mechanics::statics::{grant_delayed_ability, itself_with_threshold};
use cantrip_mechanics::{effects, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "Nonblack creatures get -2/-2 until end of turn" (CR 611.2c, 613.4c): those there as it resolves, whoever controls them. Black
/// is a word of this card's own text (CR 612.2).
fn nonblack_creatures_get_minus_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::pump_creatures_where(
        g,
        item.object,
        |g, id| !g.chars(id).colors.has(g.words(item.object).color(Color::Black)),
        -2,
        -2,
    );
    Ok(())
}

pub static CARD: CardDef = CardDef {
    delayed: &[triggered(
        THIS_ENTERS,
        nonblack_creatures_get_minus_two,
        "When this creature enters, nonblack creatures get -2/-2 until end of turn.",
    )],
    statics: &[static_ability(
        Layer::Ability,
        itself_with_threshold,
        grant_delayed_ability,
        "Threshold \u{2014} As long as there are seven or more cards in your graveyard, this creature has \"When this creature enters, nonblack creatures get -2/-2 until end of turn.\"",
    )],
    ..oracle::GLOOMDRIFTER
};
