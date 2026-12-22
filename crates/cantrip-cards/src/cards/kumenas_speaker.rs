use cantrip_api::*;
use cantrip_mechanics::statics::plus_pt;
use cantrip_oracle as oracle;

/// "This creature gets +1/+1 as long as you control another Merfolk or an Island" (CR 613.4c): this creature itself, while its
/// controller controls another permanent that is a Merfolk or an Island (CR 205.3). The two subtypes are read through the words of
/// the source's text (CR 612.2), and each permanent's type is read as the earlier layers left it, so a permanent that became one
/// counts (CR 613.1d).
fn itself_while_you_control_another_merfolk_or_island(view: &dyn LayerQuery, source: ObjectId, affected: ObjectId, _: &Chars) -> bool {
    if affected != source {
        return false;
    }
    let words = view.words(source);
    let (merfolk, island) = (words.subtype(Subtype::Merfolk), words.subtype(Subtype::Island));
    let state = view.state();
    let you = state.obj(source).controller;
    state.battlefield().iter().any(|&id| {
        let chars = view.chars(id);
        id != source && state.obj(id).controller == you && (chars.has_subtype(merfolk) || chars.has_subtype(island))
    })
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::PtModify,
        itself_while_you_control_another_merfolk_or_island,
        plus_pt::<1, 1>,
        "This creature gets +1/+1 as long as you control another Merfolk or an Island.",
    )],
    ..oracle::KUMENAS_SPEAKER
};
