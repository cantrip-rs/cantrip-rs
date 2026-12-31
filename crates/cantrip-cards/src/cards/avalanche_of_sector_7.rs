use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Avalanche of Sector 7's power is equal to the number of artifacts your opponents control" (CR 604.3, 208.2a): the artifact
/// permanents on the battlefield whose controller is an opponent of this creature's controller, read through the layers.
fn power_is_artifacts_your_opponents_control(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let opponents: Vec<PlayerId> = q.state().opponents(q.controller(source)).collect();
    let count = q
        .state()
        .battlefield()
        .iter()
        .copied()
        .filter(|&id| q.chars(id).is(CardType::Artifact) && opponents.contains(&q.controller(id)))
        .count();
    chars.power = Some(count as i32);
}

/// "Whenever an opponent activates an ability of an artifact they control" (CR 602.2, 605.3): mana abilities are abilities too, so
/// tapping an artifact for mana counts. The artifact is read as it was when the costs were paid, a sacrificed one as it last was on the
/// battlefield (CR 608.2h). The ability is about the activating player.
fn opponent_activates_ability_of_an_artifact_they_control(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let (object, player, def) = triggers::activation(q, event)?;
    let artifact_they_control = def.from == ZoneKind::Battlefield && q.chars(object).is(CardType::Artifact) && q.controller(object) == player;
    let opponent = q.state().opponents(me.controller).any(|p| p == player);
    if artifact_they_control && opponent { Fired::about(Target::Player(player)) } else { None }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ABILITY_ACTIVATED, opponent_activates_ability_of_an_artifact_they_control),
        |g, item| effects::damage_that_player(g, item, 1),
        "Whenever an opponent activates an ability of an artifact they control, Avalanche of Sector 7 deals 1 damage to that player.",
    )],
    statics: &[characteristic_defining(
        Layer::PtDefine,
        power_is_artifacts_your_opponents_control,
        "Avalanche of Sector 7's power is equal to the number of artifacts your opponents control.",
    )
    .lost_pt(0, 3)],
    ..oracle::AVALANCHE_OF_SECTOR_7
};
