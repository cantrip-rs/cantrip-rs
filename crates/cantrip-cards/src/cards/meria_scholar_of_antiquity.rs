use cantrip_api::*;
use cantrip_mechanics::targets::is_nontoken_artifact;
use cantrip_mechanics::{library, untapped_artifact_you_control};
use cantrip_oracle as oracle;

/// "An untapped nontoken artifact you control" as the permanents a cost taps (CR 118.3, 111.1): an untapped artifact that is a card,
/// not a token. A creature-artifact that came under your control this turn counts (CR 302.6 limits only {T}).
fn untapped_nontoken_artifact_you_control(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    is_nontoken_artifact(q, id) && untapped_artifact_you_control(q, asker, id)
}

/// "Tap an untapped nontoken artifact you control: Add {G}." A mana ability (CR 605.1a): the artifact is tapped as a cost
/// (CR 118.3), not with the {T} symbol, so it can be one that came under your control this turn (CR 302.6).
/// "Tap two untapped nontoken artifacts you control: Exile the top card of your library. You may play it this turn." uses the
/// same filter, two of them; it is not a mana ability (it is an ordinary activated ability, CR 605.1a).
pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(
            Cost::tap_untapped(1, untapped_nontoken_artifact_you_control),
            add(Mana::G),
            "Tap an untapped nontoken artifact you control: Add {G}.",
        ),
        ability(
            Cost::tap_untapped(2, untapped_nontoken_artifact_you_control),
            library::exile_top_card_play_this_turn,
            "Tap two untapped nontoken artifacts you control: Exile the top card of your library. You may play it this turn.",
        ),
    ],
    ..oracle::MERIA_SCHOLAR_OF_ANTIQUITY
};
