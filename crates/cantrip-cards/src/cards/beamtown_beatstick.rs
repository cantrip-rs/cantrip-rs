use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip};
use cantrip_mechanics::statics::{have_menace, plus_pt};
use cantrip_mechanics::{tokens, triggers::deals_combat_damage_to_player_or_battle_event};
use cantrip_oracle as oracle;

/// "Whenever equipped creature deals combat damage to a player or battle" (CR 510.2, 603.2c): the trigger Doomskar Warrior has for
/// itself, asked of the creature this Equipment is attached to. The Equipment's controller makes the Treasure, whoever controls the
/// creature.
fn equipped_creature_deals_combat_damage_to_player_or_battle(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    deals_combat_damage_to_player_or_battle_event(q, q.attached_to(source)?, event)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when(EventMask::DAMAGE, equipped_creature_deals_combat_damage_to_player_or_battle),
            tokens::create_a_treasure,
            "Whenever equipped creature deals combat damage to a player or battle, create a Treasure token.",
        ),
        equip(mana("{2}"), "Equip {2}"),
    ],
    statics: &[
        static_ability(Layer::Ability, attached_object, have_menace, "Equipped creature gets +1/+0 and has menace."),
        static_ability(Layer::PtModify, attached_object, plus_pt::<1, 0>, "Equipped creature gets +1/+0 and has menace.").continues(),
    ],
    ..oracle::BEAMTOWN_BEATSTICK
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
