use cantrip_api::*;
use cantrip_mechanics::statics;
use cantrip_oracle as oracle;

/// "As long as the top card of your library is black, this creature and other Vampire creatures you control" (CR 604.1, 613.1f,
/// 105.2): black among its colors, whatever else it is, an empty library having no top card; this creature whether or not it is a
/// Vampire (the ruling). "Black" and "Vampire" are words of its text (CR 612).
fn this_and_your_vampires_while_the_top_card_is_black(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    let words = q.words(source);
    q.state().library_top(q.controller(source)).is_some_and(|top| q.chars(top).colors.has(words.color(Color::Black)))
        && (affected == source || (statics::your_creatures(q, source, affected, so_far) && so_far.has_subtype(words.subtype(Subtype::Vampire))))
}

pub static CARD: CardDef = CardDef {
    // "Play with the top card of your library revealed." (CR 401.5, 701.20a)
    play_rules: &[PlayRule::RevealLibraryTop],
    statics: &[
        static_ability(
            Layer::Ability,
            this_and_your_vampires_while_the_top_card_is_black,
            statics::have_flying,
            "As long as the top card of your library is black, this creature and other Vampire creatures you control have flying.",
        ),
        static_ability(
            Layer::PtModify,
            this_and_your_vampires_while_the_top_card_is_black,
            statics::plus_pt::<2, 1>,
            "As long as the top card of your library is black, this creature and other Vampire creatures you control get +2/+1.",
        )
        .continues(),
    ],
    ..oracle::VAMPIRE_NOCTURNUS
};
