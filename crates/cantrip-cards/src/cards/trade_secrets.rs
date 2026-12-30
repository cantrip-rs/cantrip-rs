use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

const REPEAT: Question = Question::new("Repeat", "repeat the process?", "You draw two cards, then the spell's controller draws up to four", "Repeat", "Stop").no_default();

/// "Target opponent draws two cards, then you draw up to four cards. That opponent may repeat this process as many times as they choose."
/// (CR 608.2c, 121.1): the caster says how many each time. Once a pass has moved no card of either library, it isn't offered again:
/// another would do the same, so it could go on for ever (CR 733.1b).
fn trade(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    let you = item.controller;
    let left = |g: &dyn Game| [opponent, you].map(|player| g.state().zone(Zone::library(player)).len());
    loop {
        let before = left(g);
        g.draw(opponent, 2);
        g.end_sentence();
        let n = effects::how_many_to_draw_up_to(g, you, item.object, 4)?;
        g.draw(you, n);
        g.end_sentence();
        if left(g) == before || !effects::ask_may(g, opponent, item.object, Purpose::Ask(&REPEAT))? {
            return Ok(());
        }
    }
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::OPPONENT], trade), ..oracle::TRADE_SECRETS };
