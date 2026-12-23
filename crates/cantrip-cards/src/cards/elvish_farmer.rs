use cantrip_api::*;
use cantrip_mechanics::{effects, spore, tokens};
use cantrip_oracle as oracle;

/// "Sacrifice a Saproling: You gain 2 life." (CR 608.2).
fn gain_2_life_2(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    q.chars(id).has_subtype(q.words(asker.source).subtype(Subtype::Saproling))
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        spore::UPKEEP,
        spore::SAPROLING,
        ability(
            sacrifice(1, gain_2_life_2),
            effects::gain_life_amount::<2>,
            "Sacrifice a Saproling: You gain 2 life.",
        ),
    ],
    ..oracle::ELVISH_FARMER
};

pub static EXTRA: &[&CardDef] = &[&tokens::SAPROLING];
