use cantrip_api::*;
use cantrip_mechanics::{fight, targets};
use cantrip_oracle as oracle;

/// "Target creature you control fights target creature an opponent controls. If the creature the opponent controls is dealt
/// excess damage this way, add that much {R}. Until end of turn, you don't lose unspent red mana as steps and phases end."
/// The fight is the shared verb, which does nothing unless both are creatures on the battlefield (CR 701.14b). Excess damage
/// (CR 120.10) is what the fight dealt that creature above its lethal damage, after any prevention, both creatures' damage together
/// where its own was dealt to it instead (CR 614.9). The mana is added as it resolves, so it is in the pool before the keeping effect
/// begins; that effect is made even if the fight did nothing (CR 608.2b: only a target that is illegal on resolution is not
/// affected, and the keeping effect has none). "Red mana" in the keeping sentence is a color word, read through the spell's
/// words as it resolves (CR 612.1, 612.2); "{R}" is a mana symbol and stays red.
fn fight_add_red_for_the_excess_and_keep_red(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    // The fight asks both targets again; the opponent's creature is the one whose excess damage counts.
    if let Some(theirs) = targets::object(g, item, 1) {
        let excess = fight::targets_fight(g, item, 0, 1).excess_to(Target::Object(theirs));
        g.add_mana(item.controller, Mana::R, excess);
    }
    let red = g.words(item.object).color(Color::Red).mana();
    g.add_player_effect(item.controller, item.object, EffectKind::ManaKept(red), Duration::EndOfTurn);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_YOU_CONTROL, targets::CREATURE_AN_OPPONENT_CONTROLS], fight_add_red_for_the_excess_and_keep_red),
    ..oracle::THE_LAST_AGNI_KAI
};
