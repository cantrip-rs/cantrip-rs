use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// The abilities Concerted Effort hands out, in the order its text lists them: "flying ... fear, first strike, double
/// strike, landwalk, protection, trample, and vigilance." Each landwalk is an ability of its own (`ALL_LANDWALKS`: the landwalk
/// and the snow landwalk of each land type, snow landwalk, nonbasic, legendary and artifact landwalk), and protection is granted from what the creatures are protected from, beside
/// the keywords.
fn keywords() -> Vec<Keyword> {
    [Keyword::Flying, Keyword::Fear, Keyword::FirstStrike, Keyword::DoubleStrike]
        .into_iter()
        .chain(Keyword::ALL_LANDWALKS)
        .chain([Keyword::Trample, Keyword::Vigilance])
        .collect()
}

/// "At the beginning of each upkeep, creatures you control gain [each ability] until end of turn if a creature you control
/// has [it]" (CR 503.1a, 611.2a): read as the ability resolves, once for each player's upkeep, whoever's turn it is.
fn grant(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures: Vec<ObjectId> = g.permanents_of(item.controller).into_iter().filter(|&id| g.chars(id).is(CardType::Creature)).collect();
    let (mut colors, mut types, mut subtypes, mut players) = (ColorSet::NONE, TypeSet::NONE, SubtypeSet::NONE, 0u8);
    let (mut without, mut creatures_of) = (SubtypeSet::NONE, SubtypeSet::NONE);
    let (mut color_counts, mut colored_spells, mut everything) = (ColorCounts::NONE, false, false);
    let mut mana_values = ManaValueSet::NONE;
    // Protection is whatever the creatures are protected from: colors, numbers of colors, card types, creature types (Baneslayer
    // Angel's Demons and Dragons), creatures without one (Harbinger of Spring's non-Spirit creatures) or
    // creatures of one (Riders of Gavony's chosen type), mana values, colored spells, players and everything. `Chars` cannot yet hold protection from type combinations (Tsabo
    // Tavoc): whoever adds such a quality must extend this copy too.
    for &id in &creatures {
        let chars = g.chars(id);
        colors = ColorSet(colors.0 | chars.protection_colors().0);
        types = TypeSet(types.0 | chars.protection_card_types().0);
        subtypes = subtypes.union(chars.protection_subtypes);
        without = without.union(chars.protection_creatures_without);
        creatures_of = creatures_of.union(chars.protection_creatures_of);
        players |= chars.protection_players;
        color_counts = color_counts.union(chars.protection_color_counts);
        colored_spells |= chars.protection_colored_spells;
        everything |= chars.protection_everything;
        mana_values = mana_values.union(chars.protection_mana_values);
    }
    // `Chars` has come to hold protection from snow (Ronom Hulk), from permanents with
    // corruption counters on them (Geyadrone Dihada, made a creature) and from Ring-bearers (a Wraith beside Lord of the Nazgûl) too.
    let snow = creatures.iter().any(|&id| g.chars(id).protection_snow);
    let corrupted = creatures.iter().any(|&id| g.chars(id).protection_corrupted);
    let ring_bearers = creatures.iter().any(|&id| g.chars(id).protection_ring_bearers);
    // Protection from spells of a card type (Devoted Caretaker's instant spells and sorcery spells) is one more quality.
    let spell_types = TypeSet(creatures.iter().fold(0, |types, &id| types | g.chars(id).protection_spell_types.0));
    // And from spells and from permanents that were cast this turn (Emrakul, the World Anew).
    let spells = creatures.iter().any(|&id| g.chars(id).protection_spells);
    let cast_this_turn = creatures.iter().any(|&id| g.chars(id).protection_cast_this_turn);
    let protected_players: Vec<PlayerId> = g.state().seats().filter(|p| players & (1 << p.0) != 0).collect();
    instruction(g, |g| {
        effects::creatures_you_control_gain_keywords_they_have(g, item, &keywords());
        for &id in &creatures {
            if !colors.is_empty() {
                g.add_effect(item.object, id, EffectKind::Protection(colors), Duration::EndOfTurn);
            }
            if !color_counts.is_empty() {
                g.add_effect(item.object, id, EffectKind::ProtectionFromColorCounts(color_counts), Duration::EndOfTurn);
            }
            if snow {
                g.add_effect(item.object, id, EffectKind::ProtectionFromSnow, Duration::EndOfTurn);
            }
            if corrupted {
                g.add_effect(item.object, id, EffectKind::ProtectionFromCorrupted, Duration::EndOfTurn);
            }
            if ring_bearers {
                g.add_effect(item.object, id, EffectKind::ProtectionFromRingBearers, Duration::EndOfTurn);
            }
            if spells {
                g.add_effect(item.object, id, EffectKind::ProtectionFromSpells, Duration::EndOfTurn);
            }
            if cast_this_turn {
                g.add_effect(item.object, id, EffectKind::ProtectionFromCastThisTurn, Duration::EndOfTurn);
            }
            if types != TypeSet::NONE {
                g.add_effect(item.object, id, EffectKind::ProtectionFromTypes(types), Duration::EndOfTurn);
            }
            for subtype in subtypes.iter() {
                g.add_effect(item.object, id, EffectKind::ProtectionFromSubtype(subtype), Duration::EndOfTurn);
            }
            for subtype in without.iter() {
                g.add_effect(item.object, id, EffectKind::ProtectionFromCreaturesWithout(subtype), Duration::EndOfTurn);
            }
            for subtype in creatures_of.iter() {
                g.add_effect(item.object, id, EffectKind::ProtectionFromCreaturesOf(subtype), Duration::EndOfTurn);
            }
            if !mana_values.is_empty() {
                g.add_effect(item.object, id, EffectKind::ProtectionFromManaValues(mana_values), Duration::EndOfTurn);
            }
            if colored_spells {
                g.add_effect(item.object, id, EffectKind::ProtectionFromColoredSpells, Duration::EndOfTurn);
            }
            if spell_types != TypeSet::NONE {
                g.add_effect(item.object, id, EffectKind::ProtectionFromSpellTypes(spell_types), Duration::EndOfTurn);
            }
            if everything {
                g.add_effect(item.object, id, EffectKind::ProtectionFromEverything, Duration::EndOfTurn);
            }
            for &player in &protected_players {
                g.add_effect(item.object, id, EffectKind::ProtectionFromPlayer(player), Duration::EndOfTurn);
            }
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::EACH_UPKEEP,
        grant,
        "At the beginning of each upkeep, creatures you control gain flying until end of turn if a creature you control has flying. The same is true for fear, first strike, double strike, landwalk, protection, trample, and vigilance.",
    )],
    ..oracle::CONCERTED_EFFORT
};
