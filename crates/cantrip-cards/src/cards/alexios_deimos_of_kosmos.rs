use cantrip_api::*;
use cantrip_mechanics::{haste_until_end_of_turn, statics, triggers};
use cantrip_oracle as oracle;

/// "That player gains control of Alexios, untaps it, and puts a +1/+1 counter on it. It gains haste until end of turn."
/// (CR 503.1a, 108.4, 611.2a, 122.6): the player whose upkeep it is does all three, the control change lasting for good,
/// though they may control it already.
fn that_player_takes_alexios(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Player(player) = item.subject else { return Ok(()) };
    let alexios = item.object;
    g.gain_control(alexios, alexios, player, Duration::Indefinite);
    g.untap(alexios);
    g.add_counters_by(player, alexios, CounterKind::PlusOne, 1);
    g.end_sentence();
    haste_until_end_of_turn(g, alexios, alexios);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    // "can't be sacrificed" and "can't attack its owner" (CR 701.21a, 508.1c): abilities of its own, so the planeswalkers its
    // owner controls may be attacked (the 2024-07-05 ruling).
    keywords: Keywords::of(&[Keyword::Trample, Keyword::CantBeSacrificed, Keyword::CantAttackItsOwner]),
    statics: &[static_ability(
        Layer::Ability,
        statics::itself,
        statics::attacks_each_combat_if_able,
        "Alexios attacks each combat if able, can't be sacrificed, and can't attack its owner.",
    )],
    abilities: &[triggered(
        triggers::EACH_PLAYERS_UPKEEP,
        that_player_takes_alexios,
        "At the beginning of each player's upkeep, that player gains control of Alexios, untaps it, and puts a +1/+1 counter on it. It gains haste until end of turn.",
    )],
    ..oracle::ALEXIOS_DEIMOS_OF_KOSMOS
};
