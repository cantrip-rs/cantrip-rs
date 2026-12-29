use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target player discards two cards. Ninjas and Rogues you control gain menace until end of turn." (CR 701.9, 611.2c,
/// 612.2): the discard first; then the Ninjas and Rogues you control as it resolves, fixed then (the ruling), the words read
/// through the spell's own text.
fn pursuit(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::target_player_discards::<2>(g, item)?;
    g.end_sentence();
    let words = g.words(item.object);
    let (ninja, rogue) = (words.subtype(Subtype::Ninja), words.subtype(Subtype::Rogue));
    effects::permanents_you_control_where_gain(g, item, &[Keyword::Menace], |g, id| {
        let chars = g.chars(id);
        chars.has_subtype(ninja) || chars.has_subtype(rogue)
    });
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::PLAYER], pursuit), ..oracle::KAITOS_PURSUIT };
