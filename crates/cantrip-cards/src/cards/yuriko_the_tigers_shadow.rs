use cantrip_api::*;
use cantrip_mechanics::effects::reveal_top_to_hand_and_each_opponent_loses_its_mana_value;
use cantrip_mechanics::ninjutsu::commander_ninjutsu;
use cantrip_mechanics::triggers::subtype_you_control_deal_combat_damage_to_player;
use cantrip_mechanics::lands;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        commander_ninjutsu(
            mana("{U}{B}"),
            "Commander ninjutsu {U}{B} ({U}{B}, Return an unblocked attacker you control to hand: Put this card onto the battlefield from your hand or the command zone tapped and attacking.)",
        ),
        // One trigger for each Ninja that deals combat damage to a player, itself included (CR 510.2, 603.2), read through
        // the words of this card's text (CR 612).
        triggered(
            when_asked(EventMask::DAMAGE, subtype_you_control_deal_combat_damage_to_player::<{ lands::sub(Subtype::Ninja) }>),
            reveal_top_to_hand_and_each_opponent_loses_its_mana_value,
            "Whenever a Ninja you control deals combat damage to a player, reveal the top card of your library and put that card into your hand. Each opponent loses life equal to that card's mana value.",
        ),
    ],
    ..oracle::YURIKO_THE_TIGERS_SHADOW
};
