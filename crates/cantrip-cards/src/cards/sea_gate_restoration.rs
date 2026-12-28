use cantrip_api::*;
use cantrip_mechanics::{cards_in_hand, mana};
use cantrip_oracle as oracle;

/// "Draw cards equal to the number of cards in your hand plus one. You have no maximum hand size for the rest of the game."
/// (CR 121.1, 402.2, 608.2h): the hand is counted as the spell resolves, the spell itself on the stack and not in it (its
/// ruling: an empty hand draws one). The second sentence is a rule about the player for the rest of the game.
fn draw_the_hand_plus_one(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let n = cards_in_hand(g, item.controller) as u32 + 1;
    g.draw(item.controller, n);
    g.end_sentence();
    g.add_player_effect(item.controller, item.object, EffectKind::MaximumHandSize(None), Duration::Indefinite);
    Ok(())
}

/// Sea Gate, Reborn: "As this land enters, you may pay 3 life. If you don't, it enters tapped." (CR 614.1d) and "{T}: Add {U}."
pub static BACK: CardDef = CardDef {
    abilities: &[mana_ability(TAP, add(Mana::U), "{T}: Add {U}.")],
    enters: Some(mana::enters_tapped_unless_pay_three_life),
    ..oracle::SEA_GATE_REBORN
};

pub static CARD: CardDef = CardDef {
    spell: spell(&[], draw_the_hand_plus_one),
    back: Some(&BACK),
    ..oracle::SEA_GATE_RESTORATION
};
