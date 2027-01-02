use cantrip_api::*;
use cantrip_mechanics::{effects, lands, triggers};
use cantrip_oracle as oracle;

/// "You may choose a color. If you do, Allies you control gain protection from the chosen color until end of turn" (CR 702.16a,
/// 611.2c): both the choice to choose and the color are made as the ability resolves (CR 608.2d, the ruling). The Allies are the
/// permanents of that creature type its controller has then, creature or not, the word read through this card's text (CR 612).
fn allies_may_gain_protection(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if !effects::ask_may(g, item.controller, item.object, Purpose::Optional)? {
        return Ok(());
    }
    let color = cantrip_mechanics::choose_color_for(g, item.controller, item.object, ColorUse::Benefit)?;
    let ally = g.words(item.object).subtype(Subtype::Ally);
    let allies: Vec<ObjectId> = g.permanents_of(item.controller).into_iter().filter(|&id| g.chars(id).has_subtype(ally)).collect();
    instruction(g, |g| {
        for id in allies {
            g.add_effect(item.object, id, EffectKind::Protection(ColorSet::of(color)), Duration::EndOfTurn);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, triggers::this_or_another_of_subtype_you_control_enters::<{ lands::sub(Subtype::Ally) }>),
        allies_may_gain_protection,
        "Whenever this creature or another Ally you control enters, you may choose a color. If you do, Allies you control gain protection from the chosen color until end of turn.",
    )],
    ..oracle::KABIRA_EVANGEL
};
