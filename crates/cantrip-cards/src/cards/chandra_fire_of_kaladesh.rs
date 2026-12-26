use cantrip_api::*;
use cantrip_mechanics::{damage_target, effects, exile_this_then_return_it_transformed_under_its_owners_control, history, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// "{T}: Chandra deals 1 damage to target player or planeswalker. If Chandra has dealt 3 or more damage this turn, exile her, then
/// return her to the battlefield transformed under her owner's control." All the damage this object dealt this turn is counted, combat
/// damage and this ability's own among it, to whatever it was dealt (CR 120.3).
fn ping_then_spark(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    damage_target(g, item, 0, 1);
    let dealt: u32 = g.history().damage_dealt().filter(|d| d.source == item.object).map(|d| d.amount).sum();
    if dealt >= 3 {
        exile_this_then_return_it_transformed_under_its_owners_control(g, item)?;
    }
    Ok(())
}

// --- Chandra, Roaring Flame ---------------------------------------------------------------------------------------

/// "−7: Chandra deals 6 damage to each opponent. Each player dealt damage this way gets an emblem ..." Whoever was really dealt
/// damage, so none whose damage was all prevented (CR 120.3, 615.6), and the player it was redirected to if it was.
fn six_and_emblems(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let before = g.history().head() as usize;
    effects::damage_each_opponent(g, item, 6);
    let dealt = history::players_dealt_damage_by(g.history(), item.object, before);
    for player in dealt {
        tokens::create_emblem(g, player, &EMBLEM);
    }
    Ok(())
}

pub static EMBLEM: CardDef = CardDef {
    name: "Chandra, Roaring Flame emblem",
    has_cost: false,
    abilities: &[triggered(triggers::YOUR_UPKEEP, effects::source_deals_to_controller::<3>, "At the beginning of your upkeep, this emblem deals 3 damage to you.")],
    text: "At the beginning of your upkeep, this emblem deals 3 damage to you.",
    ..CardDef::BLANK
};

pub static BACK: CardDef = CardDef {
    abilities: &[
        ability(loyalty(1), effects::damage_first_target::<2>, "+1: Chandra deals 2 damage to target player or planeswalker.").targets(&[targets::PLAYER_OR_PLANESWALKER]),
        ability(loyalty(-2), effects::damage_first_target::<2>, "\u{2212}2: Chandra deals 2 damage to target creature.").targets(&[targets::CREATURE]),
        ability(
            loyalty(-7),
            six_and_emblems,
            "\u{2212}7: Chandra deals 6 damage to each opponent. Each player dealt damage this way gets an emblem with \"At the beginning of your upkeep, this emblem deals 3 damage to you.\"",
        ),
    ],
    ..oracle::CHANDRA_ROARING_FLAME
};

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::SPELL_CAST, triggers::you_cast_a_spell_of_color::<{ Color::Red as u8 }>),
            effects::untap_self,
            "Whenever you cast a red spell, untap Chandra.",
        ),
        ability(
            TAP,
            ping_then_spark,
            "{T}: Chandra deals 1 damage to target player or planeswalker. If Chandra has dealt 3 or more damage this turn, exile her, then return her to the battlefield transformed under her owner's control.",
        )
        .targets(&[targets::PLAYER_OR_PLANESWALKER]),
    ],
    back: Some(&BACK),
    ..oracle::CHANDRA_FIRE_OF_KALADESH
};

pub static EXTRA: &[&CardDef] = &[&EMBLEM];
