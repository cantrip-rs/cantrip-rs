use cantrip_api::*;
use cantrip_oracle as oracle;

/// "You have the city's blessing": the designation (CR 702.131c) ascend gives for the rest of the game (CR 702.131b), asked
/// of the player as it is now.
fn has_citys_blessing(q: &dyn Query, player: PlayerId) -> bool {
    q.state().player(player).citys_blessing
}

/// "This creature can't attack ... unless you have the city's blessing" (CR 508.1c): asked of this creature as attackers are
/// declared, "you" its controller; once declared it stays attacking (CR 506.4).
fn attacks_only_with_the_citys_blessing(q: &dyn Query, asker: &Asker, attacker: ObjectId, _: Target) -> bool {
    asker.source != attacker || has_citys_blessing(q, asker.controller)
}

/// "This creature can't ... block unless you have the city's blessing" (CR 509.1b): asked as blockers are declared.
fn blocks_only_with_the_citys_blessing(q: &dyn Query, source: ObjectId, blocker: ObjectId, _: ObjectId) -> bool {
    source != blocker || has_citys_blessing(q, q.controller(blocker))
}

/// "Ascend" (CR 702.131b: the engine gives the city's blessing the moment its controller controls ten or more permanents).
/// "You may play an additional land on each of your turns." (CR 305.2: cumulative with other such effects, the ruling.)
pub static CARD: CardDef = CardDef {
    ascend: true,
    play_rules: &[PlayRule::ExtraLandPlays(1)],
    attack_rules: &[attacks_only_with_the_citys_blessing],
    block_rules: &[blocks_only_with_the_citys_blessing],
    ..oracle::WAYWARD_SWORDTOOTH
};
