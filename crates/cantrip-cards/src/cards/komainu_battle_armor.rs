use cantrip_api::*;
use cantrip_mechanics::attach::attached_object;
use cantrip_mechanics::statics::{have_menace, plus_pt};
use cantrip_mechanics::{goad, reconfigure};
use cantrip_oracle as oracle;

/// "Whenever this creature or equipped creature deals combat damage to a player" (CR 510.2, 603.2): this creature, or the
/// creature this Equipment is attached to, dealing more than 0 combat damage to a player. The player is the trigger's subject.
/// An Equipment that is attached is not a creature (CR 702.151b), so "this creature" is only the unattached Komainu.
fn this_or_equipped_creature_deals_combat_damage_to_player(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Damage { source: dealer, target: Target::Player(p), amount, kind, .. }
            if kind.is_combat() && *amount > 0 && (*dealer == me.source || q.attached_to(me.source) == Some(*dealer)) =>
        {
            Fired::about(Target::Player(*p))
        }
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::DAMAGE, this_or_equipped_creature_deals_combat_damage_to_player),
            goad::goad_each_creature_that_player_controls,
            "Whenever this creature or equipped creature deals combat damage to a player, goad each creature that player controls.",
        ),
        reconfigure::attach(
            mana("{4}"),
            "Reconfigure {4} ({4}: Attach to target creature you control. Reconfigure only as a sorcery. While attached, this isn't a creature.)",
        ),
        reconfigure::unattach(
            mana("{4}"),
            "Reconfigure {4} ({4}: Unattach from a creature. Reconfigure only if it is attached to a creature and only as a sorcery.)",
        ),
    ],
    statics: &[
        static_ability(Layer::PtModify, attached_object, plus_pt::<2, 2>, "Equipped creature gets +2/+2 and has menace."),
        static_ability(Layer::Ability, attached_object, have_menace, "Equipped creature has menace."),
        reconfigure::NOT_A_CREATURE_WHILE_ATTACHED,
    ],
    reconfigure: true,
    ..oracle::KOMAINU_BATTLE_ARMOR
};
