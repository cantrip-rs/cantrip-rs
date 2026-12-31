use cantrip_api::*;
use cantrip_mechanics::targets::filters;
use cantrip_mechanics::{effects, tokens};
use cantrip_oracle as oracle;

/// "A Saproling" (CR 205.3m): any permanent with the type, in the word the source's text has now (CR 612.2).
fn saproling(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    q.chars(id).has_subtype(q.words(asker.source).subtype(Subtype::Saproling))
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            cost("{1}{G}").and(exile_from_graveyard_of(1, filters::creature)),
            tokens::create_a_saproling,
            "{1}{G}, Exile a creature card from your graveyard: Create a 1/1 green Saproling creature token.",
        ),
        ability(sacrifice(2, saproling), effects::gain_life_then_draw::<2, 1>, "Sacrifice two Saprolings: You gain 2 life and draw a card."),
    ],
    ..oracle::FUNGAL_PLOTS
};

pub static EXTRA: &[&CardDef] = &[&tokens::SAPROLING];
