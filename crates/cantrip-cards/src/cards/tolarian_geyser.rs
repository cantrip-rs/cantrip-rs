use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Return target creature to its owner's hand. Draw a card. If this spell was kicked, you gain 3 life." (CR 702.33d, 608.2c)
fn bounce_draw_and_gain_three_if_kicked(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::return_first_target_to_hand(g, item)?;
    g.end_sentence();
    effects::draw(g, item, 1)?;
    if item.kicked > 0 {
        g.end_sentence();
        effects::gain_life(g, item, 3)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    kicker: kicker(mana("{W}")),
    spell: spell(&[targets::CREATURE], bounce_draw_and_gain_three_if_kicked),
    ..oracle::TOLARIAN_GEYSER
};
