use cantrip_api::*;
use cantrip_mechanics::{copy, effects, targets};
use cantrip_oracle as oracle;

/// "Create a token that's a copy of target creature card exiled with this artifact, except it's a 6/6 green Dinosaur creature with
/// trample" (CR 707.2, 707.9b, 111.1): the copiable values of the card as it was printed (an exiled card is copied as it was), the
/// Dinosaur type, green, 6/6 and trample as exceptions, with the rest of the card kept.
fn create_dinosaur_copy(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    let values = copy::copy_except_its_a(g, item.object, card, Subtype::Dinosaur, ColorSet::of(Color::Green), 6, 6).with_keyword(Keyword::Trample);
    g.create_token_copies_of(values, item.controller, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{1}, {T}"), effects::exile_first_target_with_this, "Imprint \u{2014} {1}, {T}: Exile target creature card from a graveyard. Activate only as a sorcery.")
            .targets(&[targets::CREATURE_CARD_IN_A_GRAVEYARD])
            .sorcery_speed(),
        ability(
            cost("{6}"),
            create_dinosaur_copy,
            "{6}: Create a token that's a copy of target creature card exiled with this artifact, except it's a 6/6 green Dinosaur creature with trample. Activate only as a sorcery.",
        )
        .targets(&[targets::CREATURE_CARD_EXILED_WITH_THIS])
        .sorcery_speed(),
    ],
    ..oracle::DINO_DNA
};
