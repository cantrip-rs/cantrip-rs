use cantrip_api::*;
use cantrip_mechanics::{convert, effects, living_metal::LIVING_METAL, more_than_meets_the_eye, targets, triggers};
use cantrip_oracle as oracle;

/// "Target opponent loses life equal to the life that player lost this turn. If no life is lost this way, convert Blitzwing" (CR
/// 119.3, 608.2c): what the player really lost is looked at, so a player who can't lose life converts Blitzwing too.
fn repeat_the_loss(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    let lost = g.history().life_lost(player) as i32;
    if g.lose_life_together(&[(player, lost)]) == 0 {
        convert::convert_self(g, item)?;
    }
    Ok(())
}

/// "Choose flying or indestructible at random. Blitzwing gains that ability until end of turn" (CR 611.2a).
fn gain_one_at_random(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let keyword = [Keyword::Flying, Keyword::Indestructible][g.choose_at_random(2)];
    effects::gain_until_end_of_turn(g, item.object, item.object, keyword);
    Ok(())
}

pub static BACK: CardDef = CardDef {
    statics: &[LIVING_METAL],
    abilities: &[
        triggered(
            triggers::BEGINNING_OF_YOUR_COMBAT,
            gain_one_at_random,
            "At the beginning of combat on your turn, choose flying or indestructible at random. Blitzwing gains that ability until end of turn.",
        ),
        triggered(triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER, convert::convert_self, "Whenever Blitzwing deals combat damage to a player, convert it."),
    ],
    ..oracle::BLITZWING_ADAPTIVE_ASSAILANT
};

pub static CARD: CardDef = CardDef {
    ways: &[more_than_meets_the_eye::way(mana("{3}{B}"), "More Than Meets the Eye {3}{B} (You may cast this card converted for {3}{B}.)")],
    abilities: &[triggered(
        triggers::YOUR_END_STEP,
        repeat_the_loss,
        "At the beginning of your end step, target opponent loses life equal to the life that player lost this turn. If no life is lost this way, convert Blitzwing.",
    )
    .targets(&[targets::OPPONENT])],
    back: Some(&BACK),
    ..oracle::BLITZWING_CRUEL_TORMENTOR
};
