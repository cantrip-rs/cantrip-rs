use cantrip_api::*;
use cantrip_oracle as oracle;

/// "As this creature enters, flip a coin" (CR 614.1c, 705.2). What it enters as becomes part of its copiable values (CR 707.2), so
/// a creature that becomes a copy of it later is what it is; one entering as a copy of it flips a coin of its own (CR 707.5).
fn flips_a_coin_as_it_enters(g: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    let (power, toughness, keyword) =
        if g.flip_coin_for_heads(entering.controller) { (5, 2, Keyword::Haste) } else { (2, 5, Keyword::Defender) };
    let values = entering.copy.unwrap_or_else(|| g.copiable_values(entering.object));
    entering.copy = Some(values.sized(power, toughness).with_keyword(keyword));
    Ok(())
}

pub static CARD: CardDef = CardDef { enters_as_copy: Some(flips_a_coin_as_it_enters), ..oracle::MOLTEN_SENTRY };
