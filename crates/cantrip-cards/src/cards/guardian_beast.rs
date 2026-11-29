use cantrip_api::*;
use cantrip_mechanics::statics;
use cantrip_oracle as oracle;

/// "As long as this creature is untapped, noncreature artifacts you control ..." (CR 604.1, 611.3a): the artifact, as the
/// layers have made it so far, is not a creature, `controller` controls it, and the Beast is untapped.
fn protected(source_untapped: bool, chars: &Chars, controller: PlayerId, beast_controller: PlayerId) -> bool {
    source_untapped && chars.is(CardType::Artifact) && !chars.is(CardType::Creature) && controller == beast_controller
}

/// "... noncreature artifacts you control can't be enchanted. This effect doesn't remove Auras already attached to those
/// artifacts." (CR 303.4: `NoNewAuras` is judged only as an Aura would become attached.)
fn cant_be_enchanted(q: &dyn LayerQuery, source: ObjectId, host: ObjectId) -> bool {
    let s = q.state();
    protected(!s.obj(source).tapped, &q.chars(host), s.obj(host).controller, s.obj(source).controller)
}

/// "... they have indestructible ..." (CR 702.12a).
fn have_indestructible_while_untapped(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    let s = q.state();
    protected(!s.obj(source).tapped, so_far, s.obj(affected).controller, s.obj(source).controller)
}

/// "... and other players can't gain control of them." (CR 101.2, 613.1b): true for every player but the Beast's controller.
fn other_players_cant_gain_control(q: &dyn Query, asker: &Asker, permanent: ObjectId, player: PlayerId) -> bool {
    player != asker.controller && protected(!q.state().obj(asker.source).tapped, &q.chars(permanent), q.controller(permanent), asker.controller)
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Ability,
        have_indestructible_while_untapped,
        statics::have_indestructible,
        "As long as this creature is untapped, noncreature artifacts you control have indestructible.",
    )],
    targeting_rules: &[TargetingRule { kind: TargetingRuleKind::NoNewAuras, applies: cant_be_enchanted }],
    control_bans: &[other_players_cant_gain_control],
    ..oracle::GUARDIAN_BEAST
};
