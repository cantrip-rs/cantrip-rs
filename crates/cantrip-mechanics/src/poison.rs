//! Poison counters: the damage trigger shared by Pit Scorpion, Marsh Viper, Fynn, the Fangbearer and Serpent Generator's
//! Snake token (it also applies to noncombat damage, and is distinct from the poisonous keyword, CR 702.70), and the
//! poison a spell or ability gives to players.
use cantrip_api::*;

/// "That player gets N poison counters" (CR 608.2c, 122.1): the trigger's subject player gets the printed number, once for the
/// event, independently of its amount. Fynn, the Fangbearer prints it for a creature with deathtouch.
pub fn give<const N: u32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(player) = item.subject.player() {
        g.give_poison(player, N);
    }
    Ok(())
}

/// "Target player gets N poison counters" (CR 122.1f): the first target, and nothing if it is no longer legal as this resolves
/// (CR 608.2b). Hand of the Praetors (one) and, of an opponent, Persuasive Interrogators (two) print it.
pub fn target_player_gets<const N: u32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(player) = crate::targets::player(g, item, 0) {
        g.give_poison(player, N);
    }
    Ok(())
}

/// "Each opponent gets N poison counters" (CR 122.1f, 101.4), of `controller`'s opponents: one simultaneous placement
/// (`Game::give_poison_together`), not one opponent after another. Those with a choice to make about their own counters (the
/// order of replacement effects, CR 616.1) all make it, in APNAP order, before any counter is put. Phyresis Outbreak and
/// Prologue to Phyresis print it.
pub fn each_opponent_gets(g: &mut dyn Game, controller: PlayerId, amount: u32) {
    let opponents: Vec<PlayerId> = g.state().opponents(controller).collect();
    let gifts: Vec<(PlayerId, u32)> = g.state().apnap().filter(|player| opponents.contains(player)).map(|player| (player, amount)).collect();
    g.give_poison_together(&gifts);
}

/// "Whenever this creature deals damage to a player, that player gets N poison
/// counters" (CR 603.2, 608.2c). Pit Scorpion and Serpent Generator's Snake print
/// this with one counter. It is not targeted and does not require combat damage.
pub const fn on_damage_to_player<const N: u32>(text: &'static str) -> AbilityDef {
    triggered(when(EventMask::DAMAGE, crate::triggers::this_deals_damage_to_a_player), give::<N>, text)
}
