use cantrip_api::*;
use cantrip_mechanics::{ninjutsu::ninjutsu, tokens, triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT};
use cantrip_oracle as oracle;

pub static EXTRA: &[&CardDef] = &[&tokens::ILLUSION_1_1_BLUE_FLYING];

/// "Whenever this creature deals combat damage to a player, create a 1/1 blue Illusion creature token with flying." (CR 510.2,
/// 603.2, 111.1): one token for the controller, as the ability resolves.
fn make_illusion(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::ILLUSION_1_1_BLUE_FLYING, 1).map(|_| ())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ninjutsu(
            mana("{2}{U}"),
            "Ninjutsu {2}{U} ({2}{U}, Return an unblocked attacker you control to hand: Put this card onto the battlefield from your hand tapped and attacking.)",
        ),
        triggered(
            DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
            make_illusion,
            "Whenever this creature deals combat damage to a player, create a 1/1 blue Illusion creature token with flying.",
        ),
    ],
    ..oracle::MOONBLADE_SHINOBI
};
