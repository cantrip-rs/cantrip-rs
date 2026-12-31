use cantrip_api::*;
use cantrip_mechanics::targets::filters;
use cantrip_mechanics::{effects, tokens};
use cantrip_oracle as oracle;

/// "Saprolings" as the permanents a cost sacrifices (CR 109.2, 205.3m, 701.21a): any permanent of the type, token or not, creature or
/// not, the type read through this card's text (CR 612.2).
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
        ability(
            sacrifice(2, saproling),
            effects::gain_life_then_draw::<2, 1>,
            "Sacrifice two Saprolings: You gain 2 life and draw a card.",
        ),
    ],
    ..oracle::FUNGAL_PLOTS
};

/// The 1/1 green Saproling creature token the first ability makes.
pub static EXTRA: &[&CardDef] = &[&tokens::SAPROLING];
