use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Whenever Odric and at least three other creatures attack" (CR 508.1, 603.2): one declaration of attackers with Odric among
/// them and at least four creatures declared together in all (Odric plus three others). A creature put onto the battlefield
/// attacking afterwards (CR 508.4) is no part of it.
fn odric_and_three_others_attack(q: &dyn Query, odric: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::AttackersDeclared { count, .. } if *count >= 4 && q.is_attacking(odric) => Fired::PLAIN,
        _ => None,
    }
}

/// "You choose which creatures block this combat and how those creatures block." (CR 509.1, 101.1): you make this combat's
/// declaration of blockers in the defending player's place, under the same restrictions and requirements, until the combat phase
/// ends (`Duration::EndOfCombat`). The same effect Melee makes (Odric, Master Tactician's rulings).
fn choose_which_creatures_block(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_player_effect(item.controller, item.object, EffectKind::ChoosesBlocks { opponents_only: false }, Duration::EndOfCombat);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask::ATTACKERS_DECLARED, odric_and_three_others_attack),
        choose_which_creatures_block,
        "Whenever Odric and at least three other creatures attack, you choose which creatures block this combat and how those creatures block.",
    )],
    ..oracle::ODRIC_MASTER_TACTICIAN
};
