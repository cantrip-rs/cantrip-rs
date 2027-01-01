use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Return target instant or sorcery card from your graveyard to your hand. Volcanic Vision deals damage equal to that card's
/// mana value to each creature your opponents control. Exile Volcanic Vision." (CR 202.3e: X is 0 in the card's mana value;
/// CR 608.2h). With its target illegal the spell doesn't resolve, so nothing is dealt and it isn't exiled (the card's ruling).
fn vision(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    let value = g.mana_value(card);
    g.return_to_hand(&[card]);
    g.end_sentence();
    effects::damage_each_creature_opponents_control(g, item, value);
    g.end_sentence();
    effects::exile_this(g, item)
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::INSTANT_OR_SORCERY_IN_YOUR_GRAVEYARD], vision), ..oracle::VOLCANIC_VISION };
