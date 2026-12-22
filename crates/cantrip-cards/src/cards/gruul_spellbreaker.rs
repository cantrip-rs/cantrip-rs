use cantrip_api::*;
use cantrip_mechanics::statics;
use cantrip_oracle as oracle;

/// "During your turn, you ... have hexproof" (CR 702.11c, 102.1): this creature's controller, while they are the active player.
fn you_during_your_turn(q: &dyn LayerQuery, source: ObjectId, player: PlayerId) -> bool {
    q.state().obj(source).controller == player && q.state().turn.active == player
}

/// One sentence, two readers: the player's hexproof is a player keyword of this permanent, the creature's a layer 6 static ability.
pub static CARD: CardDef = CardDef {
    player_keywords: &[PlayerKeywordRule { keyword: Keyword::Hexproof, applies: you_during_your_turn }],
    statics: &[static_ability(
        Layer::Ability,
        statics::itself_during_your_turn,
        statics::have_hexproof,
        "During your turn, you and this creature have hexproof.",
    )],
    ..oracle::GRUUL_SPELLBREAKER
};
