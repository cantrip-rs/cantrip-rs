use cantrip_api::*;
use cantrip_mechanics::attach::equip;
use cantrip_mechanics::library::look_at_that_many_exile_a_nonland_and_may_cast_it;
use cantrip_mechanics::triggers::EQUIPPED_CREATURE_DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            EQUIPPED_CREATURE_DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
            look_at_that_many_exile_a_nonland_and_may_cast_it,
            "Whenever equipped creature deals combat damage to a player, look at that many cards from the top of your library. You may exile a nonland card from among them. Put the rest on the bottom of your library in a random order. You may cast the exiled card without paying its mana cost.",
        )
        .damage_amount(),
        equip(mana("{2}{U}"), "Equip {2}{U}"),
    ],
    ..oracle::THE_KEY_TO_THE_VAULT
};
