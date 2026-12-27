use cantrip_api::*;
use cantrip_mechanics::{
    lands,
    statics::{has_activated_abilities_of_revealed_library_top, itself, subtype_spell},
};
use cantrip_oracle as oracle;

/// "As long as the top card of your library is a Goblin card, this creature has all activated abilities of that card"
/// (CR 604.1, 613.1f, layer 6): a card of any type with the subtype (a kindred artifact with changeling too), the word read
/// through this permanent's text (CR 612.2).
fn goblin_top_abilities(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let goblin = view.words(source).subtype(Subtype::Goblin);
    has_activated_abilities_of_revealed_library_top(view, source, chars, |card| card.has_subtype(goblin));
}

pub static CARD: CardDef = CardDef {
    // "Play with the top card of your library revealed" (CR 401.5, 701.20a), and "you may cast Goblin spells from the top of
    // your library" (CR 601.3).
    play_rules: &[PlayRule::RevealLibraryTop, PlayRule::LibraryTopSpells(subtype_spell::<{ lands::sub(Subtype::Goblin) }>, None)],
    statics: &[static_ability(
        Layer::Ability,
        itself,
        goblin_top_abilities,
        "As long as the top card of your library is a Goblin card, this creature has all activated abilities of that card.",
    )],
    ..oracle::CONSPICUOUS_SNOOP
};
