use cantrip_api::*;
use cantrip_mechanics::lands;
use cantrip_oracle as oracle;

/// "Treefolk Seedlings's toughness is equal to the number of Forests you control." (CR 604.1).
fn toughness_equals_your_forests(
    q: &dyn LayerQuery,
    source: ObjectId,
    chars: &mut Chars,
) {
    let subtype = q.words(source).subtype(Subtype::Forest);
    chars.toughness = Some(lands::count_you_control(q, source, &|c| c.has_subtype(subtype)));
}

pub static CARD: CardDef = CardDef {
    toughness: Some(0),
    statics: &[
        characteristic_defining(
            Layer::PtDefine,
            toughness_equals_your_forests,
            "Treefolk Seedlings's toughness is equal to the number of Forests you control.",
        ),
    ],
    ..oracle::TREEFOLK_SEEDLINGS
};
