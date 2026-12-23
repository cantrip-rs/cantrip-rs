use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever an opponent sacrifices an artifact" (CR 701.21a): a Treasure sacrificed as a cost counts.
fn an_opponent_sacrifices_an_artifact(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    triggers::an_opponent_sacrifices(q, me, event, CardType::Artifact)
}

/// "This creature deals 2 damage to them": to the opponent who sacrificed, dealt by the creature (off its last-known
/// information if it has left the battlefield, CR 608.2h).
fn two_damage_to_them(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::damage_that_player(g, item, 2)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, an_opponent_sacrifices_an_artifact),
        two_damage_to_them,
        "Whenever an opponent sacrifices an artifact, this creature deals 2 damage to them.",
    )],
    ..oracle::VENGEFUL_TRACKER
};
