use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Add {R} for each tapped land your opponents control." A spell, not a mana ability (CR 605.1, 106.3): it uses the stack
/// and adds the mana as it resolves, counting the lands tapped then, every opponent's (CR 102.2, 102.3), as the layers make
/// them (CR 608.2h, 613). The mana empties from the pool at the end of the step or phase (CR 106.4, 500.5).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let opponents: Vec<PlayerId> = g.state().opponents(item.controller).collect();
    let tapped = g
        .state()
        .battlefield()
        .iter()
        .copied()
        .filter(|&id| opponents.contains(&g.controller(id)) && g.obj(id).tapped && g.chars(id).is(CardType::Land))
        .count() as u32;
    g.add_mana(item.controller, Mana::R, tapped);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::MANA_GEYSER };
