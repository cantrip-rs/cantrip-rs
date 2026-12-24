use cantrip_api::*;
use cantrip_mechanics::{effects, statics, triggers};
use cantrip_oracle as oracle;
use super::undercity::CARD as UNDERCITY;

// "Choose a Background" (CR 702.124k) does nothing in play: the deck rules read it from the Oracle text, as for Gut, True Soul Zealot.

/// "Double the toughness of each creature you control until end of turn" (CR 701.10b-c): each creature its controller has as the
/// ability resolves gets +0/+X for the toughness X it has then, every toughness read before any is doubled (CR 608.2h), in one
/// instruction.
fn double_the_toughness_of_each_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let mut pumps: Vec<(ObjectId, i32)> = Vec::new();
    for id in g.permanents_of(item.controller) {
        let chars = g.chars(id);
        if chars.is(CardType::Creature) {
            pumps.push((id, chars.toughness.unwrap_or(0)));
        }
    }
    instruction(g, |g| {
        for (creature, toughness) in pumps {
            g.add_effect(item.object, creature, EffectKind::Pump(0, toughness), Duration::EndOfTurn);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        double_the_toughness_of_each_creature,
        "Whenever Rasaad yn Bashir attacks, if you have the initiative, double the toughness of each creature you control until end of turn.",
    )
    .condition(effects::you_have_the_initiative)],
    // "Each creature you control assigns combat damage equal to its toughness rather than its power" (CR 510.1a), as Assault
    // Formation has it: the power itself is not changed.
    damage_by_toughness: &[statics::creature_you_control],
    ..oracle::RASAAD_YN_BASHIR
};

/// The Undercity dungeon that taking the initiative ventures into (CR 727.2): the gate build needs it in the card table.
pub static EXTRA: &[&CardDef] = &[&UNDERCITY];
