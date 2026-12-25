use cantrip_api::*;
use cantrip_mechanics::{choose, triggers};
use cantrip_oracle as oracle;

/// "That player chooses artifact, creature, land, or non-Aura enchantment. All nontoken permanents of that type phase out."
/// (CR 608.2d, 702.26b): any of the four, whether or not there is such a permanent, and everyone's phase out together, this
/// enchantment among them. An Aura on one that phases out still goes with it (CR 702.26g).
fn a_type_phases_out(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Player(player) = item.subject else { return Ok(()) };
    let card = g.card_id(&CARD);
    let chosen = choose::one_of(g, player, item.object, (0..4).map(|i| Label::Card(card, i)).collect())?;
    let aura = g.words(item.object).subtype(Subtype::Aura);
    let of_that_type: Vec<ObjectId> = g
        .state()
        .battlefield()
        .iter()
        .copied()
        .filter(|&id| {
            let chars = g.chars(id);
            !g.obj(id).token
                && match chosen {
                    0 => chars.is(CardType::Artifact),
                    1 => chars.is(CardType::Creature),
                    2 => chars.is(CardType::Land),
                    _ => chars.is(CardType::Enchantment) && !chars.has_subtype(aura),
                }
        })
        .collect();
    g.phase_out(&of_that_type);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::EACH_PLAYERS_UPKEEP,
        a_type_phases_out,
        "At the beginning of each player's upkeep, that player chooses artifact, creature, land, or non-Aura enchantment. All nontoken permanents of that type phase out.",
    )],
    labels: &["Artifact", "Creature", "Land", "Non-Aura enchantment"],
    ..oracle::TEFERIS_REALM
};
