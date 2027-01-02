use cantrip_api::*;
use cantrip_mechanics::{effects, spore, targets, tokens};
use cantrip_oracle as oracle;

fn saproling(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    q.chars(id).has_subtype(q.words(asker.source).subtype(Subtype::Saproling))
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        spore::UPKEEP,
        spore::SAPROLING,
        ability(sacrifice(1, saproling), effects::target_creature_gets::<-1, -1>, "Sacrifice a Saproling: Target creature gets -1/-1 until end of turn.")
            .targets(&[targets::CREATURE]),
    ],
    ..oracle::DEATHSPORE_THALLID
};

pub static EXTRA: &[&CardDef] = &[&tokens::SAPROLING];
