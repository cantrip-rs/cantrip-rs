use cantrip_api::*;
use cantrip_mechanics::{spore, tokens};
use cantrip_oracle as oracle;

/// "Sacrifice a Saproling" (CR 701.21a, 612.2): the creature type is a word of this card's text.
fn saproling(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    q.chars(id).has_subtype(q.words(asker.source).subtype(Subtype::Saproling))
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        spore::UPKEEP,
        spore::SAPROLING,
        mana_ability(sacrifice(1, saproling), add_any_color(1), "Sacrifice a Saproling: Add one mana of any color."),
    ],
    ..oracle::UTOPIA_MYCON
};

pub static EXTRA: &[&CardDef] = &[&tokens::SAPROLING];
