//! A cost holds at most `PayParts::MOST` parts, and a cost joined past it is marked as one no payment pays
//! (`Cost::overflowed`) rather than a panic as a card is compiled. So every cost a card prints is held here to fit: each
//! ability's cost and its ways of paying it, each way of casting the card, its additional, optional, kicker, escalate and splice costs,
//! and what each permission it gives adds (docs/known-issues.md, KI-129).

use cantrip_api::*;

/// Every cost `card` prints, with what it is the cost of.
fn printed_costs(card: &CardDef) -> Vec<(&'static str, Cost)> {
    let mut costs: Vec<(&str, Cost)> = Vec::new();
    for ability in card.abilities.iter().chain(card.delayed) {
        match ability {
            AbilityDef::Activated(a) => {
                costs.push((a.text, a.cost));
                costs.extend(a.cost_choice.iter().map(|c| (c.text, c.cost)));
            }
            AbilityDef::Triggered(t) => costs.extend(t.cast_option.map(|o| ("cast option", o.cost))),
            _ => {}
        }
    }
    costs.extend(card.ways.iter().flat_map(|w| [(w.text, w.cost), (w.text, w.turn_up)]));
    costs.extend(card.additional_cost.map(|c| ("additional cost", c)));
    costs.extend(card.additional_choice.iter().map(|c| (c.text, c.cost)));
    costs.extend(card.optional_cost.map(|o| ("optional cost", o.cost)));
    costs.extend(card.kicker.and_then(|k| k.extra).map(|c| ("kicker", c)));
    costs.extend(card.modal.and_then(|m| m.escalate).map(|c| ("escalate", c)));
    costs.extend(card.splice.map(|s| ("splice", s.cost)));
    for way in card.granted_ways.iter().chain(card.lasting_ways) {
        costs.push((way.text, way.additional));
        costs.extend(way.additional_choice.iter().map(|c| (c.text, c.cost)));
    }
    costs.extend(card.exile_casts.iter().map(|c| (c.text, c.additional)));
    costs
}

/// "Sacrifice a creature and a Swamp" is one instruction, and one event (CR 603.2c): one part with a rule of the group
/// (`sacrifice_together`), or one paid along with the source (`Cost::along_with`). Two parts of one cost that take objects to the
/// same place are two instructions, paid one after the other (CR 601.2h), and only a text that writes the verb twice has them:
/// craft's "Exile this permanent, Exile [materials]" (CR 702.167a).
#[test]
fn objects_one_instruction_takes_are_taken_by_one_part() {
    let table = CardTable::new(cantrip_cards::all());
    let mut found = Vec::new();
    for card in table.cards.iter() {
        for (what, cost) in printed_costs(card) {
            let taking: Vec<pay::PayPart> = cost.parts.iter().filter(|p| p.rule.does.act == pay::Act::Remove && !p.with_source && !p.crafts()).collect();
            let sourced = |p: &pay::PayPart| cost.parts.iter().any(|o| cost.parts.source_with(&o).is_some_and(|at| cost.parts.iter().nth(at) == Some(*p)));
            let twice = taking.iter().enumerate().any(|(i, a)| taking[i + 1..].iter().any(|b| a.rule.does.to == b.rule.does.to && a.rule.does.from.meets(b.rule.does.from) && !sourced(a) && !sourced(b)));
            if twice {
                found.push(format!("{}: {what}", card.name));
            }
        }
    }
    assert!(found.is_empty(), "two parts take objects to one place: {found:#?}");
}

#[test]
fn every_printed_cost_holds_all_its_parts() {
    let table = CardTable::new(cantrip_cards::all());
    let mut wrong = Vec::new();
    for card in table.cards.iter() {
        let costs = printed_costs(card);
        for (what, cost) in costs {
            if cost.overflowed() {
                wrong.push(format!("{}: {what}", card.name));
            }
        }
        // Life is a part (`pay::drawn::LIFE`), and a cast adds to the cost of the way it is cast the life that way asks and the
        // life a cost change adds (CR 118.8, Terror of the Peaks's "an additional 3 life"): each way's cost holds it besides.
        for way in card.ways {
            if way.cost.try_plus_life(1).is_none() {
                wrong.push(format!("{}: {} with life added", card.name, way.text));
            }
        }
    }
    assert!(wrong.is_empty(), "costs with more parts than a cost holds: {wrong:#?}");
}

/// What a cast or an activation joins as it is made (`cantrip_rules`' `add_extra_totals`): each cost's parts but those that take
/// permanents chosen, which each cost keeps on its own, joined with `try_and`.
fn join(a: Cost, b: Cost) -> Option<Cost> {
    let strip = |c: Cost| Cost { parts: c.parts.without_chosen_permanents(), ..c };
    strip(a).try_and(strip(b))
}

fn any_card(_: &dyn Query, _: &Asker, _: ObjectId) -> bool {
    true
}

/// The claim of KI-129 proved on the card table, not a sample: whatever a cast joins - the card's additional cost, what any
/// permission in the table adds (a granted or lasting way's, with each of its ways of paying; an exile cast's; retrace's discard
/// of a land card), escalate's, each of its own ways of paying an additional cost, its optional cost, its kicker's (each paid once
/// and paid again, multikicker's, replicate's and escalate's, `Cost::times`), the cost
/// its targets define, and the splice costs of every card in the table that could be spliced onto it, all of them at once - and whatever an activation joins (its cost and each of its ways of paying it), comes to no more than a
/// cost holds. Every permission is tried with every card it could be asked of - a card's
/// own cast from its graveyard with that card alone - and more than the game allows, so what passes here passes in play.
#[test]
fn every_join_a_cast_or_an_activation_makes_holds_all_its_parts() {
    let table = CardTable::new(cantrip_cards::all());
    // Retrace's discard of a land card (`cantrip_rules`' `RETRACE`): a discard with a filter, which adds to no other.
    let retrace = discard(1, any_card);
    // The cost the targets define (Urgent Necropsy's collect evidence X) stands as one part that joins no other.
    let of_targets = Cost { parts: pay::PayParts::one(&pay::chosen::FORAGE_BY_EXILING, 1), ..Cost::NONE };
    let mut permissions: Vec<(String, Cost, Vec<Cost>)> = vec![("none".into(), Cost::NONE, Vec::new()), ("retrace".into(), retrace, Vec::new())];
    for card in table.cards.iter() {
        for way in card.granted_ways.iter().chain(card.lasting_ways) {
            permissions.push((format!("{}: {}", card.name, way.text), way.additional, way.additional_choice.iter().map(|c| c.cost).collect()));
        }
        // A permission from the graveyard is read off its own card only (`ExileCast::from`): tried with that card below.
        for cast in card.exile_casts.iter().filter(|c| c.from != ZoneKind::Graveyard) {
            permissions.push((format!("{}: {}", card.name, cast.text), cast.additional, Vec::new()));
        }
    }
    let mut most = 0;
    let mut wrong = Vec::new();
    // The splice costs a spell could be asked together: a cast joins them all (`CostOrigin::Splice`).
    let spliced = |spell: &CardDef| {
        let costs = table.cards.iter().filter_map(|c| c.splice).filter(|s| s.onto.met_by(spell.types, &spell.subtypes)).map(|s| s.cost);
        costs.map(Some).fold(Some(Cost::NONE), |a, b| join(a?, b?))
    };
    for card in table.cards.iter() {
        let own_choices: Vec<Cost> = if card.additional_choice.is_empty() { vec![Cost::NONE] } else { card.additional_choice.iter().map(|c| c.cost).collect() };
        let optional = [Cost::NONE, card.optional_cost.map_or(Cost::NONE, |o| o.cost)];
        // A cost paid again - multikicker's and replicate's, escalate's for each mode beyond the first - is one cost paid so many
        // times (`Cost::times`), never one more part for each time: each is joined as paid once and as paid many times.
        let again = |c: Option<Cost>, times: u32| c.into_iter().flat_map(move |c| [Some(c), c.times(times)]).flatten();
        let kicker: Vec<Cost> = std::iter::once(Cost::NONE).chain(again(card.kicker.and_then(|k| k.extra), if card.kicker.is_some_and(|k| k.multi) { 7 } else { 1 })).collect();
        let escalate: Vec<Cost> = std::iter::once(Cost::NONE).chain(again(card.modal.and_then(|m| m.escalate), 3)).collect();
        let targets = [Cost::NONE, if card.cost_of_targets.is_some() { of_targets } else { Cost::NONE }];
        let Some(spliced) = spliced(card) else {
            wrong.push(format!("{}: every splice cost at once", card.name));
            continue;
        };
        let from_graveyard = card.exile_casts.iter().filter(|c| c.from == ZoneKind::Graveyard);
        let own_permissions: Vec<(String, Cost, Vec<Cost>)> = from_graveyard.map(|c| (format!("{}: {}", card.name, c.text), c.additional, Vec::new())).collect();
        for (name, additional, choices) in permissions.iter().chain(&own_permissions) {
            let way_choices: Vec<Cost> = if choices.is_empty() { vec![Cost::NONE] } else { choices.clone() };
            let Some(owed) = join(card.additional_cost.unwrap_or(Cost::NONE), *additional) else {
                wrong.push(format!("{}: additional cost with {name}", card.name));
                continue;
            };
            for &e in &escalate {
                for own in &own_choices {
                    for way in &way_choices {
                        for o in optional {
                            for &k in &kicker {
                                for t in targets {
                                    let total = [e, *own, *way, o, k, t, spliced].into_iter().try_fold(owed, join);
                                    match total {
                                        Some(total) => most = most.max(total.parts.iter().count()),
                                        None => wrong.push(format!("{}: cast with {name}", card.name)),
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        for ability in card.abilities.iter().chain(card.delayed) {
            if let AbilityDef::Activated(a) = ability {
                for choice in a.cost_choice {
                    match join(a.cost, choice.cost) {
                        Some(total) => most = most.max(total.parts.iter().count()),
                        None => wrong.push(format!("{}: {} with {}", card.name, a.text, choice.text)),
                    }
                }
            }
        }
    }
    wrong.sort();
    wrong.dedup();
    assert!(wrong.is_empty(), "joins with more parts than a cost holds: {wrong:#?}");
    assert_eq!(most, 4, "a join of {most} parts: KI-129 says the most any comes to is four");
}
