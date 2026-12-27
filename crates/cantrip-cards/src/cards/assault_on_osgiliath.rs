use cantrip_api::*;
use cantrip_mechanics::{amass, effects, tokens};
use cantrip_oracle as oracle;

/// "Amass Orcs X, then Goblins and Orcs you control gain double strike and haste until end of turn." (CR 701.47a, 611.2c,
/// 702.4, 702.10): the Army amassed is an Orc by then and is among them; the permanents are fixed as this resolves.
fn amass_then_orcs_and_goblins_strike(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    amass::amass(g, item.controller, item.object, &tokens::ORC_ARMY, Subtype::Orc, item.x as i32)?;
    g.end_sentence();
    effects::permanents_you_control_where_gain(g, item, &[Keyword::DoubleStrike, Keyword::Haste], |g, id| {
        let words = g.words(item.object);
        let chars = g.chars(id);
        chars.has_subtype(words.subtype(Subtype::Goblin)) || chars.has_subtype(words.subtype(Subtype::Orc))
    });
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], amass_then_orcs_and_goblins_strike), ..oracle::ASSAULT_ON_OSGILIATH };

pub static EXTRA: &[&CardDef] = &[&tokens::ORC_ARMY];
