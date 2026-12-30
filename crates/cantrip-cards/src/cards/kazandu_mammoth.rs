use cantrip_api::*;
use cantrip_mechanics::{effects, mana, triggers};
use cantrip_oracle as oracle;

/// Kazandu Valley, the back face, played as a land (CR 712.9): "This land enters tapped. {T}: Add {G}." The land enters tapped
/// as it enters (CR 614.1c, `mana::enters_tapped`), and the mana ability taps it for {G} (CR 605.1a).
pub static BACK: CardDef = CardDef {
    abilities: &[mana_ability(TAP, add(Mana::G), "{T}: Add {G}.")],
    enters: Some(mana::enters_tapped),
    ..oracle::KAZANDU_VALLEY
};

/// "Landfall — Whenever a land you control enters, this creature gets +2/+2 until end of turn." (CR 603.2, 611.2a): the
/// shared `effects::this_gets`, applied when the trigger resolves, so it lasts until the cleanup step of this turn.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::LANDFALL, effects::this_gets::<2, 2>, "Landfall \u{2014} Whenever a land you control enters, this creature gets +2/+2 until end of turn.")],
    back: Some(&BACK),
    ..oracle::KAZANDU_MAMMOTH
};
