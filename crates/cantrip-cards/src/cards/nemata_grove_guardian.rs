use cantrip_api::*;
use cantrip_mechanics::{effects, lands, tokens};
use cantrip_oracle as oracle;

/// "Sacrifice a Saproling" (CR 701.21a), the type read through the words of the text (CR 612.2).
fn is_saproling(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    q.chars(id).has_subtype(q.words(asker.source).subtype(Subtype::Saproling))
}

/// "Saproling creatures get +1/+1 until end of turn." (CR 611.2c): every Saproling creature on the battlefield as it resolves,
/// whoever controls it.
pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{2}{G}"), tokens::create_a_saproling, "{2}{G}: Create a 1/1 green Saproling creature token."),
        ability(
            sacrifice(1, is_saproling),
            effects::all_creatures_of_subtype_get_and_gain_until_end_of_turn::<{ lands::sub(Subtype::Saproling) }, 1, 1, 0>,
            "Sacrifice a Saproling: Saproling creatures get +1/+1 until end of turn.",
        ),
    ],
    ..oracle::NEMATA_GROVE_GUARDIAN
};

pub static EXTRA: &[&CardDef] = &[&tokens::SAPROLING];
