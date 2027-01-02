use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Each of them is a 1/1 Spirit with flying in addition to its other types." (CR 614.12, 205.1b, 613.1): they enter as such, and are so
/// for as long as they stay.
static AS_A_SPIRIT: EntersAs = EntersAs {
    subtypes: &[Subtype::Spirit],
    power_toughness: Some((1, 1)),
    keywords: Keywords::of(&[Keyword::Flying]),
    ..EntersAs::NONE
};

/// "Return all creature cards from your graveyard to the battlefield. [...] Exile Storm of Souls." (CR 608.2c, 101.4)
fn return_all_as_spirits(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let cards: Vec<(ObjectId, PlayerId)> =
        g.state().graveyard_cards(you).into_iter().filter(|&card| g.chars(card).is(CardType::Creature)).map(|card| (card, you)).collect();
    g.put_all_onto_battlefield_becoming(&cards, item, &AS_A_SPIRIT, &[])?;
    g.end_sentence();
    effects::exile_this(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], return_all_as_spirits),
    ..oracle::STORM_OF_SOULS
};
