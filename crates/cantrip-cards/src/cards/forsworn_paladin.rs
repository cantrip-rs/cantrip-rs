use cantrip_api::*;
use cantrip_mechanics::{effects, spent, targets, tokens};
use cantrip_oracle as oracle;

/// "Target creature gets +2/+0 until end of turn. If mana from a Treasure was spent to activate this ability, that creature also gains
/// deathtouch until end of turn" (CR 601.2h by way of 602.2b, 613.1f, 613.4c).
fn pump(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::target_creature_gets::<2, 0>(g, item)?;
    g.end_sentence();
    if spent::mana_from_a_treasure_spent_to_activate(g, item)
        && let Some(creature) = targets::object(g, item, 0)
    {
        effects::gain_until_end_of_turn(g, item.object, creature, Keyword::Deathtouch);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{1}{B}, {T}").and(life(1)), tokens::create_a_treasure, "{1}{B}, {T}, Pay 1 life: Create a Treasure token."),
        ability(
            cost("{2}{B}"),
            pump,
            "{2}{B}: Target creature gets +2/+0 until end of turn. If mana from a Treasure was spent to activate this ability, that creature also gains deathtouch until end of turn.",
        )
        .targets(&[targets::CREATURE]),
    ],
    mana_told_apart: ManaAsked::from(SourceKind::Treasure),
    ..oracle::FORSWORN_PALADIN
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
