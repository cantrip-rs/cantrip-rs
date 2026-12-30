use cantrip_api::*;
use cantrip_mechanics::ninjutsu;
use cantrip_mechanics::tokens;
use cantrip_mechanics::triggers::ninja_or_rogue_you_control_deal_combat_damage_to_player;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ninjutsu::ninjutsu(mana("{1}{U}"), "Ninjutsu {1}{U} ({1}{U}, Return an unblocked attacker you control to hand: Put this card onto the battlefield from your hand tapped and attacking.)"),
        triggered(
            when_asked(EventMask::DAMAGE, ninja_or_rogue_you_control_deal_combat_damage_to_player),
            tokens::create_a_treasure,
            "Whenever one or more Ninja or Rogue creatures you control deal combat damage to a player, create a Treasure token.",
        )
        .sums_per_subject(),
    ],
    ..oracle::PROSPEROUS_THIEF
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
