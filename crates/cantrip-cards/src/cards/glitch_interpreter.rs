use cantrip_api::*;
use cantrip_mechanics::{effects, manifest_dread, triggers};
use cantrip_oracle as oracle;

/// "If you control no face-down permanents" (CR 603.4, 708.2): asked as the ability would trigger and again as it resolves.
fn you_control_no_face_down_permanents(q: &dyn Query, asker: &Asker) -> bool {
    !q.permanents_of(asker.controller).into_iter().any(|id| q.obj(id).face_down)
}

/// "Return this creature to its owner's hand and manifest dread" (CR 608.2c): its controller manifests dread even if this creature has
/// left the battlefield (the ruling).
fn return_this_and_manifest_dread(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::return_this_to_hand(g, item)?;
    manifest_dread::controller_manifests_dread(g, item)
}

/// "Whenever one or more colorless creatures you control deal combat damage to a player" (CR 105.2c, 510.2, 603.2c).
fn colorless_creature_you_control_deals_combat_damage_to_a_player(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Damage { source, .. } if q.chars(*source).colors.is_empty() => triggers::creature_you_control_deals_combat_damage_to_player(q, me, event),
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            return_this_and_manifest_dread,
            "When this creature enters, if you control no face-down permanents, return this creature to its owner's hand and manifest dread.",
        )
        .condition(you_control_no_face_down_permanents),
        triggered(
            when_asked(EventMask::DAMAGE, colorless_creature_you_control_deals_combat_damage_to_a_player),
            |g, item| effects::draw(g, item, 1),
            "Whenever one or more colorless creatures you control deal combat damage to a player, draw a card.",
        )
        .sums_per_subject(),
    ],
    ..oracle::GLITCH_INTERPRETER
};
