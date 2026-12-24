use cantrip_api::*;
use cantrip_mechanics::sacrifice_chosen;
use cantrip_oracle as oracle;

/// "Whenever a source an opponent controls deals damage to you" (CR 603.2, 120.2): any damage, combat or not, from a
/// source that an opponent of this ability's controller controlled as it dealt the damage (0 damage is not dealt, CR 120.8). The player who controlled the source is
/// the trigger's subject, for "that player".
fn an_opponents_source_deals_damage_to_you(q: &dyn Query, asker: &Asker, event: &Event) -> Option<Fired> {
    let Event::Damage { controller, target: Target::Player(p), .. } = event else { return None };
    if *p == asker.controller && q.state().opponents(asker.controller).any(|o| o == *controller) {
        Fired::about(Target::Player(*controller))
    } else {
        None
    }
}

/// "That player sacrifices a permanent of their choice" (CR 701.21a, 608.2d): the opponent who controlled the source, choosing among
/// all permanents they control.
fn that_player_sacrifices_a_permanent(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = item.subject.player() else { return Ok(()) };
    sacrifice_chosen(g, player, item.object, 1, |_| true).map(drop)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::DAMAGE, an_opponents_source_deals_damage_to_you),
        that_player_sacrifices_a_permanent,
        "Whenever a source an opponent controls deals damage to you, that player sacrifices a permanent of their choice.",
    )],
    ..oracle::MICHIKO_KONDA_TRUTH_SEEKER
};
