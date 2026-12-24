use cantrip_api::*;
use cantrip_mechanics::{convert, delayed, effects::ask_may, goad, living_metal::LIVING_METAL, more_than_meets_the_eye, triggers};
use cantrip_oracle as oracle;

const LEND: Question = Question::new(
    "Slicer",
    "have that player gain control of Slicer until end of turn?",
    "Slicer untaps, is goaded and can't be sacrificed this turn. Otherwise it converts",
    "Give control",
    "Convert Slicer",
);

/// "You may have that player gain control of Slicer until end of turn. If you do, untap Slicer, goad it, and it can't be sacrificed this
/// turn. If you don't, convert it" (CR 608.2c, 701.15a, 701.21a): the goader is this ability's controller, so Slicer can't
/// attack them if it can attack someone else.
fn lend_or_convert(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let slicer = item.object;
    let Target::Player(player) = item.subject else { return Ok(()) };
    if !g.is_on_battlefield(slicer) {
        return Ok(());
    }
    if !ask_may(g, item.controller, slicer, Purpose::Ask(&LEND))? {
        return convert::convert_self(g, item);
    }
    g.gain_control(slicer, slicer, player, Duration::EndOfTurn);
    g.end_sentence();
    instruction(g, |g| {
        g.untap(slicer);
        goad::goad(g, item, slicer);
        g.add_effect(slicer, slicer, EffectKind::CantBeSacrificed, Duration::EndOfTurn);
    });
    Ok(())
}

pub static BACK: CardDef = CardDef {
    statics: &[LIVING_METAL],
    abilities: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER,
        delayed::at_end_of_combat_about_this,
        "Whenever Slicer deals combat damage to a player, convert it at end of combat.",
    )],
    delayed: &[delayed_trigger(convert::convert_self, "Whenever Slicer deals combat damage to a player, convert it at end of combat.")],
    ..oracle::SLICER_HIGH_SPEED_ANTAGONIST
};

pub static CARD: CardDef = CardDef {
    ways: &[more_than_meets_the_eye::way(mana("{2}{R}"), "More Than Meets the Eye {2}{R} (You may cast this card converted for {2}{R}.)")],
    abilities: &[triggered(
        triggers::EACH_OPPONENTS_UPKEEP,
        lend_or_convert,
        "At the beginning of each opponent's upkeep, you may have that player gain control of Slicer until end of turn. If you do, untap Slicer, goad it, and it can't be sacrificed this turn. If you don't, convert it.",
    )],
    back: Some(&BACK),
    ..oracle::SLICER_HIRED_MUSCLE
};
