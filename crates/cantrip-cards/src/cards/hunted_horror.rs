use cantrip_api::*;
use cantrip_mechanics::{targets, tokens, triggers};
use cantrip_oracle as oracle;

/// The 3/3 green Centaur creature token with protection from black (CR 111.4, 702.16a).
pub static CENTAUR_PRO_BLACK: CardDef = CardDef {
    protection: ColorSet::of(Color::Black),
    text: "Protection from black",
    ..tokens::GREEN_CENTAUR
};

/// "Target opponent creates two [of the token above]" (CR 111.2): both at once, under that player's control.
fn target_opponent_creates_two_centaurs(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    tokens::create(g, player, &CENTAUR_PRO_BLACK, 2)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        target_opponent_creates_two_centaurs,
        "When this creature enters, target opponent creates two 3/3 green Centaur creature tokens with protection from black.",
    )
    .targets(&[targets::OPPONENT])],
    ..oracle::HUNTED_HORROR
};

pub static EXTRA: &[&CardDef] = &[&CENTAUR_PRO_BLACK];
