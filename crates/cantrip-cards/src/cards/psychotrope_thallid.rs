use cantrip_api::*;
use cantrip_mechanics::{effects, spore, tokens};
use cantrip_oracle as oracle;

/// "Sacrifice a Saproling" (CR 701.21a): the creature type read through the words of this card's text (CR 612.2).
fn saproling(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    q.chars(id).has_subtype(q.words(asker.source).subtype(Subtype::Saproling))
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        spore::UPKEEP,
        spore::SAPROLING,
        ability(cost("{1}").and(sacrifice(1, saproling)), effects::draw_a_card, "{1}, Sacrifice a Saproling: Draw a card."),
    ],
    ..oracle::PSYCHOTROPE_THALLID
};

pub static EXTRA: &[&CardDef] = &[&tokens::SAPROLING];
