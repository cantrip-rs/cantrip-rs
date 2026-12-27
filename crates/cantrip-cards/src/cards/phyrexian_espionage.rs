use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Draw two cards. If this spell was kicked, each opponent discards a card." (CR 121.1, 701.9a, 702.33d): the cards are drawn first,
/// then the discard, whether the kicker was paid being asked as the spell resolves (CR 608.2c).
fn draw_two_then_each_opponent_discards_if_kicked(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::draw(g, item, 2)?;
    if item.kicked > 0 {
        g.end_sentence();
        effects::each_opponent_discards_a_card(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    kicker: kicker(mana("{1}{B}")),
    spell: spell(&[], draw_two_then_each_opponent_discards_if_kicked),
    ..oracle::PHYREXIAN_ESPIONAGE
};
