use cantrip_api::*;
use cantrip_mechanics::{regenerate, statics::plus_pt};
use cantrip_oracle as oracle;

/// "This creature gets -2/-2 as long as black is the most common color among all permanents or is tied for most common."
/// A permanent counts once for each color it has (CR 105.2). Black is read through the words of this card's text (CR 612.2), and
/// this creature's own colors as the layers have them so far (CR 613.1e).
fn black_is_most_common_among_permanents(view: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    if affected != source {
        return false;
    }
    let named = view.words(source).color(Color::Black);
    let mut counts = [0usize; 5];
    for &id in view.state().battlefield() {
        let colors = if id == source { so_far.colors } else { view.chars(id).colors };
        for color in Color::ALL {
            if colors.has(color) {
                counts[color as usize] += 1;
            }
        }
    }
    counts.iter().all(|&count| count <= counts[named as usize])
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{1}{B}"), regenerate::this_effect, "{1}{B}: Regenerate this creature.")],
    statics: &[static_ability(
        Layer::PtModify,
        black_is_most_common_among_permanents,
        plus_pt::<-2, -2>,
        "This creature gets -2/-2 as long as black is the most common color among all permanents or is tied for most common.",
    )],
    ..oracle::GOHAM_DJINN
};
