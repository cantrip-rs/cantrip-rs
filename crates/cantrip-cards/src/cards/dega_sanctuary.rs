use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers::YOUR_UPKEEP;
use cantrip_oracle as oracle;

/// You control a black or red permanent.
fn you_control_black_or_red_permanent(q: &dyn Query, me: &Asker) -> bool {
    let words = q.words(me.source);
    q.permanents_of(me.controller).into_iter().any(|id| {
        let colors = q.chars(id).colors;
        colors.has(words.color(Color::Black)) || colors.has(words.color(Color::Red))
    })
}

/// 4 if a black and a red permanent are both controlled (one permanent of both colours counts for each), otherwise 2.
fn gain_two_or_four(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let words = g.words(item.object);
    let permanents = g.permanents_of(item.controller);
    let black = permanents.iter().any(|&id| g.chars(id).colors.has(words.color(Color::Black)));
    let red = permanents.iter().any(|&id| g.chars(id).colors.has(words.color(Color::Red)));
    effects::gain_life(g, item, if black && red { 4 } else { 2 })
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        YOUR_UPKEEP,
        gain_two_or_four,
        "At the beginning of your upkeep, if you control a black or red permanent, you gain 2 life. If you control a black permanent and a red permanent, you gain 4 life instead.",
    )
    .condition(you_control_black_or_red_permanent)],
    ..oracle::DEGA_SANCTUARY
};
