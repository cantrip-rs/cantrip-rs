use cantrip_api::*;
use cantrip_mechanics::{choose, tokens, triggers};
use cantrip_oracle as oracle;

/// "Investigate" (CR 701.16a): one Clue for its controller.
fn investigate(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::investigate(g, item.controller)
}

/// "Investigate for each goaded creature you control. Then each creature you control is no longer goaded." (CR 701.15a, 701.16a): one
/// investigation for each creature some player goads, counted as the ability resolves (CR 608.2h), then every goad on the creatures
/// controlled after that ends. A creature a static ability says is goaded still is (CR 611.3a).
fn investigate_for_each_goaded_then_end_goads(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let goaded = choose::creatures_of(g, item.controller).into_iter().filter(|&id| !g.goaders(id).is_empty()).count();
    for _ in 0..goaded {
        tokens::investigate(g, item.controller)?;
    }
    g.end_sentence();
    let yours = choose::creatures_of(g, item.controller);
    g.end_goads(&yours);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, investigate, "When this creature enters, investigate."),
        triggered(
            triggers::BEGINNING_OF_YOUR_COMBAT,
            investigate_for_each_goaded_then_end_goads,
            "At the beginning of combat on your turn, investigate for each goaded creature you control. Then each creature you control is no longer goaded.",
        ),
    ],
    ..oracle::SERENE_SLEUTH
};

pub static EXTRA: &[&CardDef] = &[&tokens::CLUE];
