use cantrip_api::*;
use cantrip_mechanics::{effects, tokens};
use cantrip_oracle as oracle;

/// The 1/1 green Phyrexian Insect creature token with infect (CR 702.90). Card-local: no token in the shared set has infect.
static PHYREXIAN_INSECT: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Green)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(1),
    toughness: Some(1),
    keywords: Keywords::of(&[Keyword::Infect]),
    text: "Infect",
    ..token!(Phyrexian Insect)
};

/// "Create a 1/1 green Phyrexian Insect creature token with infect" (CR 111.1). The {2}, {T}, and charge counter removal are paid
/// as the ability is activated (CR 602.2b).
fn create_an_infect_insect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &PHYREXIAN_INSECT, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    // "This artifact enters with three charge counters on it" (CR 614.1c).
    enters: Some(effects::enters_with_counters::<{ CounterKind::Charge as usize }, 3>),
    abilities: &[
        // "{G}{G}, {T}: Put a charge counter on this artifact."
        ability(
            cost("{G}{G}, {T}"),
            effects::counters_on_self::<{ CounterKind::Charge as usize }, 1>,
            "{G}{G}, {T}: Put a charge counter on this artifact.",
        ),
        ability(
            cost("{2}, {T}").and(remove_counters(CounterKind::Charge, 1)),
            create_an_infect_insect,
            "{2}, {T}, Remove a charge counter from this artifact: Create a 1/1 green Phyrexian Insect creature token with infect.",
        ),
    ],
    ..oracle::TRIGON_OF_INFESTATION
};

pub static EXTRA: &[&CardDef] = &[&PHYREXIAN_INSECT];
