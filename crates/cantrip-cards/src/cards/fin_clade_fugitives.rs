use cantrip_api::*;
use cantrip_mechanics::encore;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "This creature can't be blocked by creatures with power 2 or less" (CR 509.1b): checked as blockers are declared, with the
    // power the blocker has then.
    keywords: Keywords::of(&[Keyword::CantBeBlockedByPowerTwoOrLess]),
    abilities: &[
        encore::ability(
            mana("{4}{G}"),
            "Encore {4}{G} ({4}{G}, Exile this card from your graveyard: For each opponent, create a token copy that attacks that opponent this turn if able. They gain haste. Sacrifice them at the beginning of the next end step. Activate only as a sorcery.)",
        ),
    ],
    delayed: &[encore::SACRIFICE],
    ..oracle::FIN_CLADE_FUGITIVES
};
