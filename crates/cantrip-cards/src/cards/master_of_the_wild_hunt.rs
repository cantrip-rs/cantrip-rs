use cantrip_api::*;
use cantrip_mechanics::{fight, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// "Tap all untapped Wolf creatures you control. Each Wolf tapped this way deals damage equal to its power to target creature. That
/// creature deals damage equal to its power divided as its controller chooses among any number of those Wolves." (CR 608.2b-d,
/// 120.3): with the target illegal nothing is tapped or dealt (the ruling). The Wolves are tapped by the effect, so a summoning-sick
/// one is tapped too, and they all deal their damage at once. The creature then deals damage equal to the power it has by then, the
/// division chosen by its controller as this resolves (the ruling): none of the Wolves may be chosen (CR 107.1c), and each chosen
/// one is dealt at least 1 (CR 608.2d), all at once.
fn hunt(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let wolf = g.words(item.object).subtype(Subtype::Wolf);
    let wolves: Vec<ObjectId> = g
        .permanents_of(item.controller)
        .into_iter()
        .filter(|&id| {
            let chars = g.chars(id);
            chars.is(CardType::Creature) && chars.has_subtype(wolf) && !g.obj(id).tapped
        })
        .collect();
    g.tap_together(&wolves);
    g.end_sentence();
    let hits: Vec<(ObjectId, Target, u32)> =
        wolves.iter().map(|&id| (id, Target::Object(creature), fight::damage_equal_to_power(g, id))).collect();
    g.damage_together(&hits);
    g.end_sentence();
    let total = fight::damage_equal_to_power(g, creature);
    if total == 0 || wolves.is_empty() {
        return Ok(());
    }
    let ask = RequestKind::ChooseDividedTargets {
        source: creature,
        candidates: wolves.iter().map(|&id| Target::Object(id)).collect(),
        total,
        up_to: false,
        max_targets: 0,
        optional: true,
        trigger: Some((item.ability, item.words)), obliged: None,
    };
    // The core holds the answer to the question: distinct Wolves of these, shares of at least 1 adding up to the total, or none.
    let Answer::Divided(shares) = g.ask(g.controller(creature), ask)? else { return Ok(()) };
    let back: Vec<(ObjectId, Target, u32)> = shares.iter().map(|&(wolf, share)| (creature, wolf, share)).collect();
    g.damage_together(&back);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::YOUR_UPKEEP, tokens::create_a_wolf, "At the beginning of your upkeep, create a 2/2 green Wolf creature token."),
        ability(
            TAP,
            hunt,
            "{T}: Tap all untapped Wolf creatures you control. Each Wolf tapped this way deals damage equal to its power to target creature. That creature deals damage equal to its power divided as its controller chooses among any number of those Wolves.",
        )
        .targets(&[targets::CREATURE]),
    ],
    ..oracle::MASTER_OF_THE_WILD_HUNT
};

pub static EXTRA: &[&CardDef] = &[&tokens::WOLF];
