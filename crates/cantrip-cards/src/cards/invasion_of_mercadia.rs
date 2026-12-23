use cantrip_api::*;
use cantrip_mechanics::{effects, tokens, triggers};
use cantrip_oracle as oracle;

/// A 1/1 blue and red Elemental creature token (CR 111.4).
pub static ELEMENTAL_1_1_BLUE_RED: CardDef = CardDef {
    colors: Some(ColorSet(ColorSet::of(Color::Blue).0 | ColorSet::of(Color::Red).0)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(1),
    toughness: Some(1),
    ..token!(Elemental)
};

/// "Create two 1/1 blue and red Elemental creature tokens. Creatures you control get +1/+0 and gain haste until end of turn."
/// (CR 111.1, 611.2): the tokens come first, so the pump and haste reach them too.
fn create_two_elementals_then_pump_and_haste(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &ELEMENTAL_1_1_BLUE_RED, 2)?;
    g.end_sentence();
    effects::creatures_you_control_get_and_gain::<1, 0, { Keywords::of(&[Keyword::Haste]).0 }>(g, item)
}

/// Kyren Flamewright: "{2}{R}, {T}, Discard a card: Create two 1/1 blue and red Elemental creature tokens. Creatures you control
/// get +1/+0 and gain haste until end of turn." (CR 602.2b: the {T} and the discard are costs.)
pub static BACK: CardDef = CardDef {
    abilities: &[ability(
        cost("{2}{R}").and(TAP).and(discard_cards(1)),
        create_two_elementals_then_pump_and_haste,
        "{2}{R}, {T}, Discard a card: Create two 1/1 blue and red Elemental creature tokens. Creatures you control get +1/+0 and gain haste until end of turn.",
    )],
    ..oracle::KYREN_FLAMEWRIGHT
};

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        |g, item| effects::may_discard_to_draw(g, item, 2),
        "When this Siege enters, you may discard a card. If you do, draw two cards.",
    )],
    back: Some(&BACK),
    ..oracle::INVASION_OF_MERCADIA
};

/// The card-local token the Kyren ability creates, registered in the card table.
pub static EXTRA: &[&CardDef] = &[&ELEMENTAL_1_1_BLUE_RED];
