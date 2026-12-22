use cantrip_api::*;
use cantrip_mechanics::triggers::{A_PLAYER_WINS_A_FLIP, BEGINNING_OF_YOUR_COMBAT};
use cantrip_mechanics::{double, effects, partner_with};
use cantrip_oracle as oracle;

/// "Double Okaun's power and toughness until end of turn" (CR 701.10a-b): one doubling for each flip won by any player (CR 705.2),
/// each reading the power and toughness Okaun has when it resolves (CR 608.2h).
fn double_okaun(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    double::power_and_toughness(g, item.object, item.object);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        partner_with!(
            "Zndrsplt, Eye of Wisdom",
            "Partner with Zndrsplt, Eye of Wisdom (When this creature enters, target player may put Zndrsplt into their hand from their library, then shuffle.)"
        ),
        triggered(
            BEGINNING_OF_YOUR_COMBAT,
            effects::flip_coins_until_you_lose_a_flip,
            "At the beginning of combat on your turn, flip a coin until you lose a flip.",
        ),
        triggered(
            A_PLAYER_WINS_A_FLIP,
            double_okaun,
            "Whenever a player wins a coin flip, double Okaun's power and toughness until end of turn.",
        ),
    ],
    ..oracle::OKAUN_EYE_OF_CHAOS
};
