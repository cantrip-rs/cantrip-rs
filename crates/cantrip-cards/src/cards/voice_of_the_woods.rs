use cantrip_api::*;
use cantrip_mechanics::{lands, tokens, untapped_subtype_you_control};
use cantrip_oracle as oracle;

/// "Create a 7/7 green Elemental creature token with trample." (CR 111.1, 111.4). Printed only by Voice of the Woods, so the
/// token is this card's own, the generic X/X green Elemental made 7/7 with trample.
pub static GREEN_ELEMENTAL_7_7_TRAMPLE: CardDef = CardDef {
    power: Some(7),
    toughness: Some(7),
    keywords: Keywords::of(&[Keyword::Trample]),
    ..tokens::ELEMENTAL_X_X_GREEN
};

fn create_the_elemental(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &GREEN_ELEMENTAL_7_7_TRAMPLE, 1)?;
    Ok(())
}

/// "Tap five untapped Elves you control" (CR 118.3, 602.2b): any five untapped Elves you control, Voice of the Woods among them
/// if it is untapped and summoning sick (the ruling), tapped as the cost is paid.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        tap_untapped(5, untapped_subtype_you_control::<{ lands::sub(Subtype::Elf) }>),
        create_the_elemental,
        "Tap five untapped Elves you control: Create a 7/7 green Elemental creature token with trample. (It can deal excess combat damage to the player or planeswalker it's attacking.)",
    )],
    ..oracle::VOICE_OF_THE_WOODS
};

pub static EXTRA: &[&CardDef] = &[&GREEN_ELEMENTAL_7_7_TRAMPLE];
