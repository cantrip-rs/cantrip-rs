use cantrip_api::*;
use cantrip_mechanics::{double, library, triggers};
use cantrip_oracle as oracle;

/// "Double the power of each other creature you control until end of turn. Those creatures gain vigilance until end of
/// turn." Both are about the creatures Rhonas's controller controls other than Rhonas as the ability resolves (CR 611.2c, 701.10b).
fn double_power_and_vigilance(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let others: Vec<ObjectId> =
        g.permanents_of(item.controller).into_iter().filter(|&id| id != item.object && g.chars(id).is(CardType::Creature)).collect();
    double::power_of_each(g, item.object, &others);
    g.end_sentence();
    instruction(g, |g| {
        for &id in &others {
            g.add_effect(item.object, id, EffectKind::AddKeywords(Keywords::of(&[Keyword::Vigilance])), Duration::EndOfTurn);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            double_power_and_vigilance,
            "When God-Eternal Rhonas enters, double the power of each other creature you control until end of turn. Those creatures gain vigilance until end of turn.",
        ),
        triggered(
            triggers::THIS_DIES_OR_IS_EXILED,
            |g, item| library::may_put_what_this_became_into_library(g, item, LibraryPlace::FromTop(2)).map(drop),
            "When God-Eternal Rhonas dies or is put into exile from the battlefield, you may put it into its owner's library third from the top.",
        ),
    ],
    ..oracle::GOD_ETERNAL_RHONAS
};
