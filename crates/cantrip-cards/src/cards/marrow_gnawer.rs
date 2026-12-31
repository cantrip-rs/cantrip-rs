use cantrip_api::*;
use cantrip_mechanics::{lands, statics, tokens};
use cantrip_oracle as oracle;

/// "A Rat", read through this card's words (CR 612): any permanent with the creature type.
fn rat(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    q.chars(id).has_subtype(q.words(asker.source).subtype(Subtype::Rat))
}

/// "Create X 1/1 black Rat creature tokens, where X is the number of Rats you control." The Rat sacrificed to pay is gone by then.
fn create_rats(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_x_where_x_is_the_number_you_control(g, item, &tokens::RAT, Subtype::Rat)
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(Layer::Ability, statics::all_of_subtype::<{ lands::sub(Subtype::Rat) }>, statics::have_fear, "All Rats have fear.")],
    abilities: &[ability(
        cost("{T}").and(sacrifice(1, rat)),
        create_rats,
        "{T}, Sacrifice a Rat: Create X 1/1 black Rat creature tokens, where X is the number of Rats you control.",
    )],
    ..oracle::MARROW_GNAWER
};

pub static EXTRA: &[&CardDef] = &[&tokens::RAT];
