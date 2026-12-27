use cantrip_api::*;
use cantrip_mechanics::lands::sub;
use cantrip_mechanics::{protection, statics, tokens, triggers};
use cantrip_oracle as oracle;

/// "Create a 3/3 black Wraith creature token with menace. Then if you control nine or more Wraiths, Wraiths you control have base
/// power and toughness 9/9 until end of turn." (CR 111.1, 608.2c, 611.2c, 613.4b): the new token counts, and what has the subtype
/// then is set, and nothing that comes later. The type is a word of this card's text (CR 612.2).
fn wraith_then_nine_nines(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::WRAITH_3_3_BLACK_MENACE, 1)?;
    let word = g.words(item.object).subtype(Subtype::Wraith);
    let wraiths: Vec<ObjectId> = g.permanents_of(item.controller).into_iter().filter(|&id| g.chars(id).has_subtype(word)).collect();
    if wraiths.len() >= 9 {
        instruction(g, |g| {
            for id in wraiths {
                g.add_effect(item.object, id, EffectKind::SetPt(9, 9), Duration::EndOfTurn);
            }
        });
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::INSTANT_OR_SORCERY_YOU_CAST,
        wraith_then_nine_nines,
        "Whenever you cast an instant or sorcery spell, create a 3/3 black Wraith creature token with menace. Then if you control nine or more Wraiths, Wraiths you control have base power and toughness 9/9 until end of turn.",
    )],
    statics: &[static_ability(
        Layer::Ability,
        statics::your_of_subtype::<{ sub(Subtype::Wraith) }>,
        protection::from_ring_bearers_apply,
        "Wraiths you control have protection from Ring-bearers.",
    )],
    ..oracle::LORD_OF_THE_NAZG_L
};

pub static EXTRA: &[&CardDef] = &[&tokens::WRAITH_3_3_BLACK_MENACE];
