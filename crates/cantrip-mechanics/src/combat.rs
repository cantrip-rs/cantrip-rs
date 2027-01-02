//! Combat recipes several cards print.

use cantrip_api::*;

/// "This creature can't be blocked by [subtype creatures]" (CR 509.1b) as a `CardDef::block_rules` entry, `SUBTYPE` a `Subtype` as
/// `u16` (`lands::sub`): a creature with that subtype, read through the source's own text (CR 612), may block anything but it.
/// Juggernaut and Bog Rats (Walls) and Stromkirk Noble (Humans) print it (Clockwork Swarm, Otarian Juggernaut and Rampart Crawler
/// too).
pub fn cant_be_blocked_by_subtype<const SUBTYPE: u16>(q: &dyn Query, source: ObjectId, blocker: ObjectId, attacker: ObjectId) -> bool {
    source != attacker || !q.chars(blocker).has_subtype(crate::lands::word(q, source, SUBTYPE))
}

/// "This creature can't be blocked by [color] creatures" (CR 509.1b) as a `CardDef::block_rules` entry, `COLOR` a `Color` as `u8`, read
/// through the source's own text (CR 612.2). Elder Spawn (red) and Dauthi Horror (white) print it.
pub fn cant_be_blocked_by_color<const COLOR: u8>(q: &dyn Query, source: ObjectId, blocker: ObjectId, attacker: ObjectId) -> bool {
    source != attacker || !q.chars(blocker).colors.has(q.words(source).color(Color::ALL[COLOR as usize]))
}

/// "This creature can't be blocked except by Walls" / "can't be blocked by non-Wall creatures" (CR 509.1b) as a
/// `CardDef::block_rules` entry: only a Wall, read through the source's own text (CR 612), may block it. Flow of Maggots and
/// Evil Eye of Orms-by-Gore print it.
pub fn cant_be_blocked_except_by_walls(q: &dyn Query, source: ObjectId, blocker: ObjectId, attacker: ObjectId) -> bool {
    source != attacker || q.chars(blocker).has_subtype(q.words(source).subtype(Subtype::Wall))
}

/// "Enchanted creature / Equipped creature can't be blocked except by Walls" (CR 509.1b) as a `CardDef::block_rules` entry: a rule
/// of the Aura's or Equipment's, not an ability the creature has, so it holds for a creature that has lost its abilities (CR
/// 113.1a, 613.1f). "Wall" is read through the source's own text (CR 612.2). Invisibility and Prowler's Helm print it.
pub fn attached_creature_cant_be_blocked_except_by_walls(q: &dyn Query, source: ObjectId, blocker: ObjectId, attacker: ObjectId) -> bool {
    q.obj(source).attached_to != Some(attacker) || q.chars(blocker).has_subtype(q.words(source).subtype(Subtype::Wall))
}

/// "This creature can't be blocked as long as it's attacking alone" (CR 509.1b, 506.5) as a `CardDef::block_rules` entry: nothing may
/// block it while it is the only attacking creature (`targets::attacking_alone`). Blocks are judged as blockers are declared, so
/// an attacker that leaves combat before then makes it the only one, and one that leaves afterwards undoes no block. Dream
/// Prowler, Gutter Skulker and Yuan-Ti Malison print it.
pub fn this_cant_be_blocked_while_attacking_alone(q: &dyn Query, source: ObjectId, _: ObjectId, attacker: ObjectId) -> bool {
    source != attacker || !crate::targets::attacking_alone(q, attacker)
}

/// "This creature can't be blocked by creatures with power 3 or greater" (CR 509.1b): check current power
/// when blockers are declared. Amrou Kithkin and April O'Neil, Kunoichi Trainee print it.
pub fn power_three_or_greater_cant_block(q: &dyn Query, source: ObjectId, blocker: ObjectId, attacker: ObjectId) -> bool {
    source != attacker || q.chars(blocker).power.unwrap_or(0) < 3
}

/// "Non-Eye creatures you control can't attack" (CR 508.1c) as a `CardDef::attack_rules` entry: a creature of your own that is not an Eye,
/// the Eye read through the source's own text (CR 612), may not attack. Evil Eye of Orms-by-Gore and Evil Eye of Urborg print it.
pub fn non_eye_creatures_you_control_cant_attack(q: &dyn Query, asker: &Asker, attacker: ObjectId, _: Target) -> bool {
    let source = asker.source;
    let chars = q.chars(attacker);
    chars.has_subtype(q.words(source).subtype(Subtype::Eye)) || !chars.is(CardType::Creature) || q.controller(source) != q.controller(attacker)
}

/// "This creature can't attack a player it has already attacked this turn" (CR 508.1c) as a `CardDef::attack_rules` entry: a
/// player it was declared as an attacker of earlier this turn. Attacking a planeswalker that player controls, or a battle they
/// protect, is not attacking the player (CR 508.1b), and entering the battlefield attacking is no attack (CR 508.4). One that
/// left and returned is a new object, which has attacked nobody (CR 400.7). Bloodthirster and Port Razer print it.
pub fn this_cant_attack_a_player_it_attacked_this_turn(q: &dyn Query, asker: &Asker, attacker: ObjectId, defender: Target) -> bool {
    attacker != asker.source
        || defender.player().is_none()
        || !q.history().this_turn().iter().any(|r| matches!(r.event, Event::Attacks { attacker: a, defender: d, .. } if a == attacker && d == defender))
}

/// "Each player may attack only the nearest opponent in the chosen direction and planeswalkers controlled by that opponent" (CR
/// 508.1c) as a `CardDef::attack_rules` entry of `def`, whose `labels` are left and right in that order (`choose::chosen_option`): turn
/// order goes to the left (CR 101.4), so the nearest opponent to the left is the first after the attacking creature's controller, and
/// to the right the last, whoever has left the game passed over. With no direction chosen nothing is restricted. A battle is neither
/// that opponent nor a planeswalker, whoever protects it, so no one may attack one (CR 506.3, 101.2). Creatures put onto the
/// battlefield attacking are not declared (Mystic Barrier's ruling). Mystic Barrier and Pramikon, Sky Rampart print it.
pub fn attack_only_the_nearest_opponent(q: &dyn Query, asker: &Asker, def: &'static CardDef, attacker: ObjectId, attacked: Target) -> bool {
    let Some(direction) = crate::choose::chosen_option(q, asker, def) else { return true };
    let mut others = q.state().turn_order_from(q.controller(attacker)).skip(1);
    let nearest = if direction == 0 { others.next() } else { others.last() };
    match attacked {
        Target::Player(player) => Some(player) == nearest,
        Target::Object(id) => q.chars(id).is(CardType::Planeswalker) && Some(q.controller(id)) == nearest,
        _ => false,
    }
}

/// "This creature can't block creatures with power 2 or greater" (CR 509.1b): as the source, a blocker, would block an attacker
/// whose current power is 2 or more, as blockers are declared. Ironclaw Orcs and Brassclaw Orcs print it.
pub fn this_cant_block_power_two_or_greater(q: &dyn Query, source: ObjectId, blocker: ObjectId, attacker: ObjectId) -> bool {
    source != blocker || q.chars(attacker).power.unwrap_or(0) < 2
}

/// "This creature can't block as long as there are seven or more cards in your graveyard" (CR 509.1b, 207.2c) as a
/// `CardDef::block_rules` entry: the source may not block while its controller has threshold, asked as blockers are declared.
/// Childhood Horror and Frightcrawler print it.
pub fn this_cant_block_while_threshold(q: &dyn Query, source: ObjectId, blocker: ObjectId, _: ObjectId) -> bool {
    blocker != source || !crate::threshold(q, q.controller(source))
}

/// "Creatures with power less than this creature's power can't block it" (CR 509.1b): of a possible block with the source as
/// the attacker, the blocker's power must be at least its own, both as they are as blockers are declared. A block that has been
/// made stands if powers change afterwards, since this is only asked when blocks are declared. Formation Breaker and Elusive
/// Otter print it.
pub fn power_less_than_its_cant_block_it(q: &dyn Query, source: ObjectId, blocker: ObjectId, attacker: ObjectId) -> bool {
    source != attacker || q.chars(blocker).power.unwrap_or(0) >= q.chars(source).power.unwrap_or(0)
}

/// "[This creature] can't be blocked this turn except by creatures with haste" (CR 509.1b): the restriction on the creature `on`,
/// as an attacker, that only a creature with haste as blockers are declared may block it. It says nothing of its blocking, nor of
/// a block already made. A card lists `EXCEPT_BY_HASTE` in its `lasting_block_rules` and the resolved ability adds
/// `EffectKind::BlockRestriction` for it. Gingerbrute, Resilient Roadrunner and Speed, Young Avenger print it.
pub fn except_by_haste(q: &dyn Query, on: ObjectId, blocker: ObjectId, attacker: ObjectId) -> bool {
    on != attacker || q.chars(blocker).has(Keyword::Haste)
}

/// The `LastingBlockRule` of `except_by_haste`.
pub const EXCEPT_BY_HASTE: LastingBlockRule = LastingBlockRule { text: "Can't be blocked except by creatures with haste", allows: except_by_haste };

/// "[This creature] can't be blocked this turn except by creatures with defender" (CR 509.1b, 702.3a): the like of
/// `except_by_haste`, for defender. Sabertooth Alley Cat ("creatures without defender can't block this creature this turn") and
/// Tin Street Dodger print it.
pub fn except_by_defender(q: &dyn Query, on: ObjectId, blocker: ObjectId, attacker: ObjectId) -> bool {
    on != attacker || q.chars(blocker).has(Keyword::Defender)
}

/// The `LastingBlockRule` of `except_by_defender`.
pub const EXCEPT_BY_DEFENDER: LastingBlockRule =
    LastingBlockRule { text: "Can't be blocked except by creatures with defender", allows: except_by_defender };

/// "This creature can't be blocked this turn [by/except by ...]" as an ability's effect (not `effects::this_cant_be_blocked_this_turn`, which
/// is unblockable outright): a resolved effect on this creature, not an
/// ability it gains (CR 113.1a, 611.2c), so it lasts the turn whatever abilities the creature loses afterwards (CR 613.1f) and ends
/// if the creature leaves the battlefield (CR 400.7). The card lists the `LastingBlockRule` it restricts by first in its
/// `lasting_block_rules` (`EXCEPT_BY_HASTE`, `NO_POWER_TWO_OR_LESS_BLOCKERS`). Gingerbrute, Resilient Roadrunner, Cavern Stomper and
/// Verdant Outrider print it.
pub fn this_gets_its_block_rule_this_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_effect(item.object, item.object, EffectKind::BlockRestriction { card: item.ability.card, index: 0 }, Duration::EndOfTurn);
    Ok(())
}

/// "Target creature can't be blocked this turn [by/except by ...]" (CR 509.1b, 611.2c): the same effect on the first target; the card
/// lists the `LastingBlockRule` first in its `lasting_block_rules`. Nothing if the target is no longer legal (CR 608.2b).
/// Firefright Mage and Ghirapur Guide print it.
pub fn target_creature_gets_its_block_rule_this_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(creature) = crate::targets::object(g, item, 0) {
        g.add_effect(item.object, creature, EffectKind::BlockRestriction { card: item.ability.card, index: 0 }, Duration::EndOfTurn);
    }
    Ok(())
}

/// "This creature can't be blocked by creatures with greater power" (CR 509.1b), as a `CardDef::block_rules` entry: of a possible
/// block, the blocker's power against the source's, both as they are as blockers are declared; a block that has been made stands
/// if powers change afterwards (the rulings). Prehistoric Pet and Locke, Treasure Hunter print it.
pub fn greater_power_cant_block_this(q: &dyn Query, source: ObjectId, blocker: ObjectId, attacker: ObjectId) -> bool {
    attacker != source || q.chars(blocker).power <= q.chars(source).power
}

/// "Can't be blocked by creatures with power 2 or less" (CR 509.1b): asked of each possible block while the effect lasts, the blocker's
/// power as blockers are declared; a block already made stands if powers change afterwards (the rulings), and a creature with no power
/// can't block it either. Cavern Stomper and Verdant Outrider print it.
pub fn power_two_or_less_cant_block(q: &dyn Query, on: ObjectId, blocker: ObjectId, attacker: ObjectId) -> bool {
    on != attacker || q.chars(blocker).power.is_some_and(|power| power > 2)
}

/// The `LastingBlockRule` of `power_two_or_less_cant_block`.
pub const NO_POWER_TWO_OR_LESS_BLOCKERS: LastingBlockRule =
    LastingBlockRule { text: "Can't be blocked by creatures with power 2 or less", allows: power_two_or_less_cant_block };

/// "Attacking one of your opponents" (CR 508.1b, 508.4): `creature`, whoever controls it, is attacking a player who is an
/// opponent of `you`. One attacking a planeswalker or a battle attacks no player, so it is not one; neither is one attacking you.
/// Martial Impetus, Oviya, Automech Artisan and Seifer, Balamb Rival print it.
pub fn attacking_one_of_your_opponents(state: &GameState, you: PlayerId, creature: ObjectId) -> bool {
    state.attackers.iter().any(|a| a.id == creature && matches!(a.target, Target::Player(p) if state.opponents(you).any(|o| o == p)))
}

/// "This creature must be blocked if able" (CR 509.1c) as a `CardDef::must_be_blocked` entry: the requirement is on this creature as
/// an attacker, and any creature that can block it obeys it. A creature that can't be blocked, or that nothing able to block can
/// reach, is required nothing (the rulings). Vinebred Brawler, Raphael, Ninja Destroyer and Fear of Being Hunted print it.
pub fn this_must_be_blocked_if_able(_: &dyn Query, source: ObjectId, attacker: ObjectId) -> bool {
    attacker == source
}

/// "All creatures able to block this creature do so" (CR 509.1c) as a `CardDef::block_requirements` entry: a requirement on every
/// creature able to block this one as it attacks, where `this_must_be_blocked_if_able` is content with one blocker. A creature that
/// can't block it (CR 509.1b) is required nothing, which the core judges. Golgari Decoy, Nath's Elite and Treeshaker Chimera
/// print it.
pub fn all_creatures_able_to_block_this_do_so(_: &dyn Query, source: ObjectId, _: ObjectId, attacker: ObjectId) -> bool {
    attacker == source
}

/// "All creatures block each combat if able" (CR 509.1c) as a `CardDef::blocks_each_combat` entry: one requirement on every creature
/// that may block an attacker, obeyed by blocking any one of them. Grand Melee and Invasion Plans print it.
pub fn all_creatures_block_if_able(_: &dyn Query, _: ObjectId, _: ObjectId) -> bool {
    true
}

/// "All creatures able to block target creature this turn do so" (CR 509.1c, 611.2c): a rule of the game about every creature there
/// is as blockers are declared, not a characteristic of the ones there as the spell resolves, so one that enters, untaps or becomes
/// a creature later in the turn is taken in; one not able to block the target (tapped, or without reach when it flies) is
/// required nothing. The card lists `ALL_CREATURES_ABLE_TO_BLOCK_IT_DO_SO` first in its `lasting_rules`. Nothing if the target is
/// no longer legal (CR 608.2b). Dangerous (Armed // Dangerous) and Lead (Destined // Lead) print it.
pub fn all_creatures_able_to_block_target_do_so(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(attacker) = crate::targets::object(g, item, 0) else { return Ok(()) };
    g.add_lasting_rule(item, 0, Target::Object(attacker), Duration::EndOfTurn);
    Ok(())
}

/// The rule `all_creatures_able_to_block_target_do_so` makes, as the card's first `lasting_rules` entry.
pub const ALL_CREATURES_ABLE_TO_BLOCK_IT_DO_SO: LastingRule = LastingRule {
    text: "All creatures able to block target creature this turn do so.",
    rule: LastingRuleKind::MustBlockTheOneNamed,
    applies: creature_other_than_the_one_named,
};

fn creature_other_than_the_one_named(q: &dyn Query, _: &Asker, about: Target, id: ObjectId) -> bool {
    about != Target::Object(id) && q.chars(id).is(CardType::Creature)
}

/// "[Wanted] creatures banded with [`creature`] gain [`keyword`] until end of turn" (CR 702.22c, 611.2c): the other creatures of
/// `creature`'s attacking band that `wanted` accepts as `item` resolves, read from last-known information if `creature` has left
/// (CR 608.2h), and none that joins or enters later. Icatian Skirmishers ("all creatures banded with it gain first strike") and
/// Urza's Engine ("attacking creatures banded with this creature gain trample") print it.
pub fn creatures_banded_with_gain(g: &mut dyn Game, item: &StackItem, creature: ObjectId, keyword: Keyword, wanted: impl Fn(&dyn Game, ObjectId) -> bool) {
    let banded = g.creatures_banded_with(creature);
    let gaining: Vec<ObjectId> =
        crate::effects::creatures_on_the_battlefield(&*g).into_iter().filter(|id| banded.contains(id) && wanted(&*g, *id)).collect();
    instruction(g, |g| {
        for id in gaining {
            crate::effects::gain_until_end_of_turn(g, item.object, id, keyword);
        }
    });
}

/// "An unblocked creature" (CR 509.1h, 508.4d): an attacking creature that is not blocked, from the declare blockers step on -
/// before blockers are declared an attacking creature is neither blocked nor unblocked. Veteran Bodyguard, Kjeldoran Royal Guard
/// and Forcefield print it, and ninjutsu and sneak return one (`unblocked_attacker_you_control`).
pub fn is_unblocked(q: &dyn Query, id: ObjectId) -> bool {
    q.state().turn.step() >= Step::DeclareBlockers && q.is_attacking(id) && !q.is_blocked(id) && q.chars(id).is(CardType::Creature)
}

/// "An unblocked attacking creature you control" (CR 509.1h): `is_unblocked`, so none before blockers are declared. What
/// ninjutsu (CR 702.49a) and sneak (CR 702.190a) return to their owner's hand.
pub fn unblocked_attacker_you_control(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    q.controller(id) == asker.controller && is_unblocked(q, id)
}

/// "Each creature you control with toughness greater than its power": `statics::creature_you_control`, with its toughness above its power as
/// it is asked. Ghalta the Immovable and Tapestry Warden print it for combat damage ("assigns combat damage equal to its
/// toughness rather than its power", CR 510.1a), and Tapestry Warden for stationing (CR 702.184c).
pub fn your_creature_with_toughness_greater_than_power(q: &dyn Query, asker: &Asker, creature: ObjectId) -> bool {
    let chars = q.chars(creature);
    crate::statics::creature_you_control(q, asker, creature) && chars.toughness.unwrap_or(0) > chars.power.unwrap_or(0)
}

/// What a creature that enters attacking attacks when its effect names nothing (CR 508.4): its controller chooses among
/// `Query::enter_attacking_targets`, and a lone candidate is taken without asking. None when there is nothing to attack. Raph & Mikey,
/// Troublemakers and Gut, True-Soul Zealot print it.
pub fn choose_attack_target(g: &mut dyn Game, you: PlayerId, source: ObjectId) -> Result<Option<Target>, Suspend> {
    let candidates = g.enter_attacking_targets(you);
    choose_among(g, you, source, &candidates)
}

/// `choose_attack_target` among these (CR 508.4): the controller chooses what a creature that enters attacking attacks, out
/// of `candidates`; a lone candidate is taken without asking, and None when there is none.
pub fn choose_among(g: &mut dyn Game, you: PlayerId, source: ObjectId, candidates: &[Target]) -> Result<Option<Target>, Suspend> {
    Ok(match candidates.len() {
        0 => None,
        1 => Some(candidates[0]),
        _ => {
            let ask = RequestKind::ChooseTarget { replacing: None, ability: None, label: "Choose what it attacks as it enters attacking: a player, a planeswalker or a battle.", slot_player: None, together: None,
                source,
                purpose: Purpose::EnterAttacking,
                candidates: candidates.to_vec(),
                optional: false,
                least: 1,
                count: 1,
                any_number: false, obliged: None,
            };
            match g.ask(you, ask)? {
                Answer::Targets(t) => t.first().copied().or(Some(candidates[0])),
                _ => Some(candidates[0]),
            }
        }
    })
}

/// `count` of `token`, each attacking (tapped when `tapped`) what its controller chooses for it (CR 508.4): `choose_attack_target` once per
/// token, asked only when there is a choice and before any token is made, and the ones that attack the same thing created
/// together (CR 101.4). Nothing is made when there is nothing to attack. Hero of Bladehold and Dalkovan Encampment print it
/// with two, Otharri, Suns' Glory with one for each experience counter and Najeela, the Blade-Blossom with one, all tapped; Parhelion II's
/// Angels are not.
pub fn create_attacking_of_your_choice(g: &mut dyn Game, you: PlayerId, source: ObjectId, token: CardId, count: usize, tapped: bool) -> Result<Vec<ObjectId>, Suspend> {
    let mut chosen: Vec<Target> = Vec::new();
    for _ in 0..count {
        match choose_attack_target(g, you, source)? {
            Some(target) => chosen.push(target),
            None => break,
        }
    }
    create_attacking(g, you, token, tapped, &chosen)
}

/// "Each player being attacked" (CR 508.1b): the players that at least one creature still attacking is attacking, each once. A
/// creature removed from combat no longer attacks anyone (CR 506.4), and one attacking a planeswalker or a battle is not attacking a
/// player. Counted as the ability resolves (CR 608.2h). Amber Gristle O'Maul, Apothecary White and Iron Mastiff print it.
pub fn players_being_attacked(q: &dyn Query) -> u32 {
    let mut attacked: Vec<PlayerId> = Vec::new();
    for attacker in q.state().attackers.iter() {
        if let Target::Player(player) = attacker.target
            && !attacked.contains(&player)
        {
            attacked.push(player);
        }
    }
    attacked.len() as u32
}

/// A player and the planeswalkers they control: what "that player or a planeswalker they control" can be attacked as
/// (CR 508.4, 508.5). Adeline, Resplendent Cathar prints it.
pub fn player_or_their_planeswalkers(g: &dyn Game, player: PlayerId) -> Vec<Target> {
    let state = g.state();
    let mut out = vec![Target::Player(player)];
    out.extend(
        state
            .battlefield()
            .iter()
            .copied()
            .filter(|&id| state.obj(id).controller == player && g.chars(id).is(CardType::Planeswalker))
            .map(Target::Object),
    );
    out
}

/// What `creature` is attacking (CR 508.1b): a player, a planeswalker or a battle, and `Target::None` once it or what it attacked was
/// removed from combat (CR 506.4, 506.4c). One that has left the battlefield is judged as it last was there (CR 608.2h). Scriv, the
/// Obligator's Contract asks it, and `player_or_planeswalker_attacked`.
pub fn attacked_by(q: &dyn Query, creature: ObjectId) -> Target {
    let attacker = q.state().attackers.iter().find(|a| a.id == creature);
    attacker.map_or_else(|| q.attacked_as_it_left(creature), |a| a.target)
}

/// "The player or planeswalker it's attacking" (CR 508.1b): what `attacked_by` answers, if it is a player or a permanent that still is
/// a planeswalker. A battle is neither (CR 310.5). Fathom Fleet Swordjack and Kitesail Skirmisher print it.
pub fn player_or_planeswalker_attacked(q: &dyn Query, creature: ObjectId) -> Option<Target> {
    match attacked_by(q, creature) {
        Target::Object(id) if !crate::targets::permanent(q, id) || !q.chars(id).is(CardType::Planeswalker) => None,
        Target::None | Target::Ability(_) => None,
        attacked => Some(attacked),
    }
}

/// One `token` of `you`'s for each of `attacking`, attacking (tapped when `tapped`) what that entry names (CR 508.4): all of
/// them created together as one instruction (CR 101.4, 603.2c), whatever each attacks (`Game::create_tokens_attacking_each`).
/// The effect names no defender ("tapped and attacking"): each target was chosen with `choose_attack_target` before any
/// token is made, and a further token a replacement makes attacks what its controller chooses. Hero of Bladehold and The
/// Last Ronin's Technique print it.
pub fn create_attacking(g: &mut dyn Game, you: PlayerId, token: CardId, tapped: bool, attacking: &[Target]) -> Result<Vec<ObjectId>, Suspend> {
    let others = g.enter_attacking_targets(you);
    let entries: Vec<EntersAttacking> = attacking.iter().map(|&defender| EntersAttacking { defender, others: others.clone() }).collect();
    g.create_tokens_attacking_each(token, you, tapped, &entries)
}

/// "[For each of them,] create a tapped and attacking token that's a copy of [it][, except ...]" (CR 508.4, 707.2): one token of
/// the controller of `item` for each of `copies`, all created together (CR 603.6a). The effect names nothing the tokens attack, so
/// that player chooses for each of them before any is made (`choose_attack_target`), and what a further token a replacement
/// makes attacks as well. There is always something to attack: an opponent still in the game is one, a player "can't be attacked"
/// too (CR 508.4c). The tokens made. Mirror-Style Master, Redoubled Stormsinger, Altaïr Ibn-La'Ahad and Phantom Steed print it.
pub fn create_copies_tapped_and_attacking(g: &mut dyn Game, item: &StackItem, copies: &[Copiable]) -> Result<Vec<ObjectId>, Suspend> {
    let you = item.controller;
    let others = g.enter_attacking_targets(you);
    let mut attacking: Vec<(Copiable, EntersAttacking)> = Vec::new();
    for &values in copies {
        if let Some(defender) = choose_attack_target(g, you, item.object)? {
            attacking.push((values, EntersAttacking { defender, others: others.clone() }));
        }
    }
    if attacking.is_empty() {
        return Ok(Vec::new());
    }
    g.create_token_copies_attacking_each(&attacking, you, true)
}

/// "Enchanted creature ... can't be blocked by more than one creature" (CR 509.1b): `blocker_limits` rule of an
/// Aura, with no "has" a rule of the Aura's, not an ability the creature gains (CR 113.1a); a creature that loses all its
/// abilities is still under it (CR 613.1f). Alpha Authority and Meltstrider's Resolve print it.
pub fn one_blocker_at_most(q: &dyn Query, source: ObjectId, attacker: ObjectId) -> Option<usize> {
    (q.obj(source).attached_to == Some(attacker)).then_some(1)
}

/// "Each creature you control can't be blocked by more than one creature" (CR 509.1b, 113.1a): a `blocker_limits` rule of the
/// source's own, not an ability the creatures gain; a creature that has lost all its abilities is still under it. Yuan Shao, the
/// Indecisive and Familiar Ground print it.
pub fn creatures_you_control_one_blocker_at_most(q: &dyn Query, source: ObjectId, attacker: ObjectId) -> Option<usize> {
    (q.controller(attacker) == q.controller(source)).then_some(1)
}

/// "Creatures with flying can't block creatures you control" (CR 509.1b): a `block_rules` entry; a creature with flying, whoever
/// controls it, may not block an attacker the source's controller controls. Storm, Windrider and Bower Passage print it.
pub fn flyers_cant_block_creatures_you_control(q: &dyn Query, source: ObjectId, blocker: ObjectId, attacker: ObjectId) -> bool {
    q.controller(attacker) != q.controller(source) || !q.chars(blocker).has(Keyword::Flying)
}

/// "This creature can block any number of creatures" (CR 509.1a): a `block_capacities` rule of the creature's own. Wall of
/// Glare, Noble Ox, Palace Guard and Avatar of Hope print it.
pub fn can_block_any_number(_: &dyn Query, source: ObjectId, blocker: ObjectId) -> Option<BlockCapacity> {
    (source == blocker).then_some(BlockCapacity::AnyNumber)
}

/// "This creature can block an additional creature each combat" (CR 509.1a): a `block_capacities` rule of the creature's
/// own. Two-Headed Giant of Foriys, Foriysian Interceptor and Lairwatch Giant print it.
pub fn can_block_an_additional_creature(_: &dyn Query, source: ObjectId, blocker: ObjectId) -> Option<BlockCapacity> {
    (source == blocker).then_some(BlockCapacity::Additional(1))
}

/// "Tap any number of untapped [permanents] you control" (CR 701.26a, 608.2d), and how many were "tapped this way": the item's
/// controller chooses, as it resolves, among the untapped permanents they control that `keep` accepts (one that came under their
/// control this turn too), and the chosen ones are tapped together. None is a number too, so "you may tap any number" is the same
/// instruction. Guild Summit, Jaddi Lifestrider, Orphans of the Wheat and Yotia Declares War print it.
pub fn tap_any_number_you_control(g: &mut dyn Game, item: &StackItem, keep: ObjectFilter) -> Result<u32, Suspend> {
    Ok(tap_any_number_of_yours(g, item, keep)?.len() as u32)
}

/// `tap_any_number_you_control`, and which permanents were "tapped this way". Urge to Feed puts a counter on each.
pub fn tap_any_number_of_yours(g: &mut dyn Game, item: &StackItem, keep: ObjectFilter) -> Result<Vec<ObjectId>, Suspend> {
    let you = item.controller;
    let asker = g.item_asker(item, you);
    let untapped: Vec<ObjectId> = g.permanents_of(you).into_iter().filter(|&id| !g.obj(id).tapped && keep(g, &asker, id)).collect();
    let chosen = crate::choose::select(g, you, item.object, Purpose::Tap, untapped.clone(), Selection::listed(crate::select::ANY_NUMBER, &untapped, untapped.clone()))?;
    g.tap_together(&chosen);
    g.end_sentence();
    Ok(chosen.into_iter().filter(|&id| g.obj(id).tapped).collect())
}

/// "Tap any number of untapped creatures you control. This creature gets +1/+1 until end of turn for each creature tapped this
/// way" (`tap_any_number_you_control`, CR 611.2a) as a resolved ability's effect: this creature may be among them, if it has
/// vigilance. Orphans of the Wheat and Siege Striker print it.
pub fn tap_any_number_of_creatures_then_grow(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let tapped = tap_any_number_you_control(g, item, crate::targets::filters::creature)? as i32;
    g.add_effect(item.object, item.object, EffectKind::Pump(tapped, tapped), Duration::EndOfTurn);
    Ok(())
}

/// Remove this blocker from combat; creatures it blocked that had become blocked by only this creature this combat
/// become unblocked (False Orders and Imprison). History matters: another blocker leaving earlier does not qualify
/// an attacker that had been blocked by two creatures (CR 509.1h, 509.3g).
pub fn remove_from_combat_and_unblock(g: &mut dyn Game, blocker: ObjectId) {
    let unblocked: Vec<ObjectId> = g.state().blocks.iter().filter(|b| b.blocker == blocker).map(|b| b.attacker).filter(|&attacker| {
        let mut seen = false;
        for record in crate::history::this_combat(g) {
            if let Some((other, blocked)) = record.event.becomes_blocked_by() {
                if blocked == attacker {
                    if other != blocker { return false; }
                    seen = true;
                }
            }
        }
        seen
    }).collect();
    g.remove_from_combat(blocker);
    g.end_sentence();
    instruction(g, |g| {
        for &attacker in &unblocked { g.become_unblocked(attacker); }
    });
}

/// Assign an existing creature to block a chosen attacker as an effect, rather than declaring it as a blocker.
/// False Orders and Balduvian Warlord print this instruction. The choice is not a target. The caller supplies the
/// attacking population and performs any preceding removal/unblocking instruction.
pub fn choose_attacker_to_block(g: &mut dyn Game, asker: &Asker, blocker: Option<ObjectId>, attackers: &[ObjectId]) -> Result<(), Suspend> {
    let Some(blocker) = blocker.filter(|&b| is_live(g,b)) else { return Ok(()) };
    let candidates = attackers.iter().copied().filter(|&a| is_live(g,a) && g.is_attacking(a)
        && g.defending_player(a) == Some(g.controller(blocker))).map(Target::Object).collect();
    if let Some(Target::Object(attacker)) = crate::choose::one_target(g,asker.controller,asker.source,candidates,"Choose an attacking creature to block")? {
        g.change_blocks(&[],&[],&[(blocker,attacker)]);
    }
    Ok(())
}

/// Exchange the blocking associations of two attackers (General Jarkeld) or of two blockers (Sorrow's Path).
/// Each instruction explicitly requires that the exchanged assignments could be made. Shared unchanged edges stay
/// shared for Jarkeld; Sorrow's Path removes both creatures from combat before assigning their new blocks.
pub fn swap_blocks(g: &mut dyn Game, first: Option<ObjectId>, second: Option<ObjectId>, attacking: bool) {
    let (Some(first),Some(second)) = (first,second) else { return };
    if first == second || !is_live(g,first) || !is_live(g,second) { return; }
    if attacking {
        if !g.is_attacking(first) || !g.is_attacking(second) || !g.is_blocked(first) || !g.is_blocked(second) { return; }
    } else if !g.is_blocking(first) || !g.is_blocking(second) { return; }
    let ending: Vec<_> = g.state().blocks.iter().filter(|b| {
        let id = if attacking { b.attacker } else { b.blocker }; id == first || id == second
    }).map(|b| (b.blocker,b.attacker)).collect();
    let starting: Vec<_> = ending.iter().map(|&(b,a)| {
        if attacking { (b,if a == first {second} else {first}) }
        else { (if b == first {second} else {first},a) }
    }).collect();
    if !g.block_reassignment_allowed(&ending,&starting) { return; }
    if attacking { g.change_blocks(&[],&ending,&starting); }
    else { g.change_blocks(&[first,second],&ending,&starting); }
}

/// "You may reselect which player or permanent [that attacking creature] is attacking" (CR 508.4, 508.5): the players and
/// permanents offered are those the creature's controller could attack, so it is never made to attack its controller, and
/// an answer of none leaves it attacking what it was. Nothing for a creature that is not attacking. It is not newly
/// declared as an attacker, so nothing triggers on attacking. `source` is the spell or ability asking. Tuvok, Chief Tactical
/// Officer and Misleading Signpost print it.
pub fn may_reselect_what_it_attacks(g: &mut dyn Game, item: &StackItem, creature: ObjectId) -> Result<(), Suspend> {
    may_reselect_among(
        g,
        item,
        creature,
        "Reselect which player or permanent that creature is attacking (choose none to leave it attacking what it was).",
        |_| true,
    )
}

/// `may_reselect_what_it_attacks` among the candidates `keep` keeps, asked with `label`: Capricopian's "reselect which player"
/// offers players alone, the one it already attacks left out. Nothing is asked when `keep` leaves nothing.
pub fn may_reselect_among(
    g: &mut dyn Game,
    item: &StackItem,
    creature: ObjectId,
    label: &'static str,
    keep: impl Fn(Target) -> bool,
) -> Result<(), Suspend> {
    if !g.is_attacking(creature) {
        return Ok(());
    }
    let mut candidates = g.enter_attacking_targets(g.obj(creature).controller);
    candidates.retain(|&t| keep(t));
    if candidates.is_empty() {
        return Ok(());
    }
    let ask = RequestKind::ChooseTarget {
        replacing: None,
        ability: None,
        label,
        slot_player: None,
        together: None,
        source: item.object,
        purpose: Purpose::ReselectAttackTarget,
        candidates,
        optional: true,
        least: 0,
        count: 1,
        any_number: false, obliged: None,
    };
    let Answer::Targets(chosen) = g.ask(item.controller, ask)? else { return Ok(()) };
    if let Some(&defender) = chosen.first() {
        g.set_attack_target(creature, defender);
    }
    Ok(())
}

/// "During combat" (CR 506.1): any step of the combat phase, beginning of combat through end of combat. Yuriko, Blade of the
/// Mighty ("During combat, players can't cast spells") and Jade Statue print it.
pub fn during_combat(q: &dyn Query) -> bool {
    matches!(
        q.state().turn.step(),
        Step::BeginCombat | Step::DeclareAttackers | Step::DeclareBlockers | Step::CombatDamage | Step::EndOfCombat
    )
}

/// "... activate abilities that aren't mana abilities" during combat (CR 101.2, 602.5) as a `CardDef::activation_rules` entry: any
/// permanent's activated ability but a mana ability (CR 605.1a), which stays allowed. Yuriko, Blade of the Mighty and Hand to Hand
/// print it.
pub fn no_activating_during_combat(q: &dyn Query, _: &Asker, _: PlayerId, _: ObjectId, def: &ActivatedDef) -> bool {
    !during_combat(q) || def.is_mana_ability()
}

/// "Cast this spell only during combat before blockers are declared" (CR 601.3): from the beginning of combat step through
/// the declare attackers step, of any combat phase (the 2013 ruling). Blaze of Glory, Disharmony, Gorilla War Cry, Panic and
/// Winter's Chill print it.
pub fn cast_only_before_blockers(q: &dyn Query, _: &Asker) -> bool {
    matches!(q.state().turn.step(), Step::BeginCombat | Step::DeclareAttackers)
}

/// "Cast this spell only during combat after blockers are declared" (CR 506.8b, 506.8c): from the beginning of the declare
/// blockers step through the end of combat step of any combat phase, whether or not a creature blocked. A combat phase that
/// skipped its declare blockers step, nothing attacking (CR 508.8), has no such time, its end of combat step included (CR
/// 506.8f). Aleatory and Chaotic Strike print it.
pub fn cast_only_after_blockers(q: &dyn Query, _: &Asker) -> bool {
    match q.state().turn.step() {
        Step::DeclareBlockers | Step::CombatDamage => true,
        // This combat phase's own declare blockers step: it has begun since the phase did.
        Step::EndOfCombat => q.history().this_turn().iter().rev().find_map(|r| match r.event {
            Event::StepBegan { step: Step::DeclareBlockers } => Some(true),
            Event::StepBegan { step: Step::BeginCombat } => Some(false),
            _ => None,
        }) == Some(true),
        _ => false,
    }
}

/// "Cast this spell / activate only before blockers are declared" (CR 506.8b, 506.8d, 506.8e, 506.8g): the turn has not reached the
/// declare blockers step of its first combat phase - any step before it, so a precombat main phase too, but not a later combat
/// phase's steps, even when an effect ended the first before blockers were declared (CR 725.2d), nor the end of combat step of
/// a combat with no attackers (CR 508.8). Rapid Fire prints it as a cast
/// restriction (`CardDef::cast_only_if`), Acidic Dagger as an activation condition.
pub fn before_blockers_are_declared(q: &dyn Query, _: &Asker) -> bool {
    q.state().turn.step() < Step::DeclareBlockers && in_first_combat_phase_or_before(q)
}

/// "Activate only during combat" (CR 602.5b, 506.1): `during_combat` as the condition of an activated ability,
/// or of a spell, "Cast this spell only during combat" (CR 601.3). Jade Statue and Mandate of Peace print one.
pub fn activate_only_during_combat(q: &dyn Query, _: &Asker) -> bool {
    during_combat(q)
}

/// "Cast this spell / activate only before the combat damage step" (CR 506.8d, 506.8e, 506.8g): any step of the turn up to the
/// combat damage step, but only of the turn's first combat phase, so not in its end of combat step nor in a later combat phase
/// (Aurelia, the Warleader's is too late), even when the damage step of the first was skipped or an effect ended it first
/// (Merciful Mandate, CR 725.2d). Berserk and Angus Mackenzie print it, as a cast restriction
/// (`CardDef::cast_only_if`) and an activation condition.
pub fn only_before_combat_damage_step(q: &dyn Query, _: &Asker) -> bool {
    q.state().turn.step() < Step::CombatDamage && in_first_combat_phase_or_before(q)
}

/// "Cast this spell only after combat" (CR 506.8, 506.8d): once the turn's first combat phase is over - in a postcombat main
/// phase or the ending phase, or during a later combat phase of the turn. A turn whose combat phase was skipped has its
/// postcombat main phase after the precombat main phase (CR 505.1a), which is where the skipped phase's place was (as
/// CR 506.8e places a skipped phase's point for "before"). Glyph of Reincarnation and Jabari's Influence print it.
pub fn cast_only_after_combat(q: &dyn Query, _: &Asker) -> bool {
    match q.state().turn.step() {
        Step::PostcombatMain | Step::End | Step::Cleanup => true,
        Step::BeginCombat | Step::DeclareAttackers | Step::DeclareBlockers | Step::CombatDamage | Step::EndOfCombat => {
            !in_first_combat_phase_or_before(q)
        }
        _ => false,
    }
}

/// How many times `step` has begun this turn.
fn began_this_turn(q: &dyn Query, step: Step) -> usize {
    q.history().this_turn().iter().filter(|r| matches!(r.event, Event::StepBegan { step: s } if s == step)).count()
}

/// Whether the turn has not yet left its first combat phase (CR 506.8d): no beginning of combat step but the current one has
/// begun - every combat phase has one (CR 506.1), even one an effect ends before its end of combat step (CR 725.2d-e) - and no
/// postcombat main phase, which follows a skipped combat phase too (CR 505.1a, 506.8e).
fn in_first_combat_phase_or_before(q: &dyn Query) -> bool {
    began_this_turn(q, Step::BeginCombat) <= 1 && began_this_turn(q, Step::PostcombatMain) == 0
}

/// "Activate only before attackers are declared" (CR 506.8a, 506.8d): the turn has not reached the declare attackers step of its
/// first combat phase - so not in a later combat phase's beginning of combat step, even when an effect ended the first before
/// attackers were declared (Merciful Mandate, CR 725.2d). Arcum's Whistle and Norritt print it (and it is the second half of
/// `during_opponents_turn_before_attackers`).
pub fn before_attackers_are_declared(q: &dyn Query, _: &Asker) -> bool {
    q.state().turn.step() < Step::DeclareAttackers && in_first_combat_phase_or_before(q)
}

/// "Cast this spell / activate only during an opponent's turn, before attackers are declared" (CR 506.8a, 506.8d, 506.8e,
/// 506.8g): the active player is an opponent of the controller and `before_attackers_are_declared`. Nettling Imp and Siren's
/// Call print it.
pub fn during_opponents_turn_before_attackers(q: &dyn Query, asker: &Asker) -> bool {
    q.state().opponents(asker.controller).any(|p| p == q.state().turn.active) && before_attackers_are_declared(q, asker)
}

/// "Activate only during your turn, before attackers are declared" (CR 506.8a, 506.8d, 602.5b): the active player is the
/// controller and `before_attackers_are_declared`. Hua Tuo, Honored Physician, Norwood Priestess, Shu Farmer, Temple Elder and
/// Xiahou Dun, the One-Eyed print it.
pub fn during_your_turn_before_attackers(q: &dyn Query, asker: &Asker) -> bool {
    crate::your_turn(q, asker) && before_attackers_are_declared(q, asker)
}

/// "Whenever an opponent attacks with creatures, if two or more of those creatures are attacking you and/or planeswalkers you
/// control" as the intervening "if" (CR 603.4) of a trigger on the declaration (`Event::AttackersDeclared`): of the creatures
/// that opponent declared (CR 508.1), those attacking this ability's controller or a planeswalker they control. Asked as the
/// ability triggers (the history leaves out the batch being judged, so every creature now attacking was just declared) and
/// again as it resolves: then "those creatures" are the ones the declaration's `Event::Attacks` records hold - a creature put
/// onto the battlefield attacking afterwards was never declared (CR 508.4) - and one still on the battlefield counts by what it
/// attacks now, so one removed from combat (CR 506.4: phased out too) or whose planeswalker has been (CR 506.4c) does not,
/// while one that has left the battlefield counts by the player or planeswalker it was attacking as it left (Mangara's ruling
/// of 2020-06-23 on this sentence; `Query::attacked_as_it_left`) - nothing, if that planeswalker had left, changed controller
/// or phased out first (CR 506.4c), however it is now. That planeswalker is asked of as it is if it is still on the
/// battlefield, and as it last was there if it has left it too (CR 608.2h). One that is phased out is treated as though it
/// doesn't exist (CR 702.26b): it is no planeswalker you control, and what was attacking it doesn't count. Mangara, the
/// Diplomat and Tomik, Wielder of Law print it.
pub fn two_or_more_attacking_you_or_your_planeswalkers(q: &dyn Query, asker: &Asker) -> bool {
    let me = asker.controller;
    let mine = |target: Target| match target {
        Target::Player(p) => p == me,
        // As it is on the battlefield, or as it last existed there once it has left it (`Query::controller` and `Query::chars`
        // give its last-known information then, CR 608.2h). They give a phased-out one's too, which is not asked for here.
        Target::Object(o) => !q.obj(o).zone.is(ZoneKind::PhasedOut) && q.controller(o) == me && q.chars(o).is(CardType::Planeswalker),
        _ => false,
    };
    let this_combat = crate::history::this_combat(q);
    if !this_combat.iter().any(|r| matches!(r.event, Event::AttackersDeclared { .. })) {
        return q.state().attackers.iter().filter(|a| mine(a.target)).count() >= 2;
    }
    this_combat
        .iter()
        .filter_map(|r| match r.event {
            Event::Attacks { attacker, .. } => Some(attacker),
            _ => None,
        })
        .filter(|&attacker| match q.state().attackers.iter().find(|a| a.id == attacker) {
            Some(now) => mine(now.target),
            None => mine(q.attacked_as_it_left(attacker)),
        })
        .count()
        >= 2
}

fn compel_target_filter(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    let Target::Object(id) = t else { return false };
    crate::targets::permanent(q, id)
        && q.chars(id).is(CardType::Creature)
        && !q.chars(id).has_subtype(q.words(asker.source).subtype(Subtype::Wall))
        && q.controller(id) == q.state().turn.active
        && q.obj(id).controlled_since < q.state().turn.number
}

/// "Target non-Wall creature the active player has controlled continuously since the beginning of the turn" (CR 115.1, 302.6).
/// Nettling Imp and Norritt print it; Arcum's Whistle words it its own way.
pub const COMPEL_TARGET: TargetSpec = target(compel_target_filter);

/// "That creature attacks this turn if able" (CR 508.1d, 611.2a): the card's `lasting_rules` entry, started by
/// `must_attack_and_destroy_if_it_doesnt`. Nettling Imp and Norritt print it; Arcum's Whistle words it its own way.
pub const MUST_ATTACK_THIS_TURN: LastingRule = LastingRule {
    text: "That creature attacks this turn if able.",
    rule: LastingRuleKind::MustAttack,
    applies: crate::lasting_rules::the_object_named,
};

/// "Target creature attacks this turn if able" (CR 508.1d, 611.2c) as a whole effect: a requirement on the one creature
/// targeted, the card's `lasting_rules` entry being `MUST_ATTACK_THIS_TURN` with the card's own text. Nothing if the
/// target is no longer legal (CR 608.2b). Rage Nimbus, Heckling Fiends, Shipwreck Singer, Imp's Taunt, Into the Fray and
/// Courtly Provocateur print it.
pub fn target_creature_attacks_this_turn_if_able(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(creature) = crate::targets::object(g, item, 0) {
        g.add_lasting_rule(item, 0, Target::Object(creature), Duration::EndOfTurn);
    }
    Ok(())
}

/// "That creature must be blocked this turn if able" (CR 509.1c, 611.2c): one requirement on the creature the rule names, obeyed
/// by any creature that blocks it. The card's `lasting_rules` entry, started by `target_creature_must_be_blocked_this_turn` or
/// `this_must_be_blocked_this_turn`. Goldenhide Ox, Loathsome Catoblepas and Satyr Piper print it.
pub const MUST_BE_BLOCKED_THIS_TURN: LastingRule = LastingRule {
    text: "That creature must be blocked this turn if able.",
    rule: LastingRuleKind::MustBeBlocked,
    applies: crate::lasting_rules::the_object_named,
};

/// "Target creature must be blocked this turn if able" (CR 509.1c, 611.2c): `MUST_BE_BLOCKED_THIS_TURN`, the card's first
/// `lasting_rules` entry, about the first target. Nothing if it is no longer legal (CR 608.2b). Satyr Piper, Goldenhide Ox,
/// Enlarge and King Harald's Revenge print it.
pub fn target_creature_must_be_blocked_this_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(creature) = crate::targets::object(g, item, 0) {
        g.add_lasting_rule(item, 0, Target::Object(creature), Duration::EndOfTurn);
    }
    Ok(())
}

/// "This creature must be blocked this turn if able" (CR 509.1c, 611.2c): `MUST_BE_BLOCKED_THIS_TURN`, the card's first
/// `lasting_rules` entry, about the ability's own source. Loathsome Catoblepas prints it.
pub fn this_must_be_blocked_this_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_lasting_rule(item, 0, Target::Object(item.object), Duration::EndOfTurn);
    Ok(())
}

/// "Target creature can't block this creature this turn" (CR 509.1b, 611.2c): an effect on the first target that names the
/// ability's source as the one attacker it can't block; it may block any other, and any other creature may block this one. The
/// source as the object it was when the ability was activated (CR 400.7). Nothing if the target is no longer legal (CR 608.2b).
/// Auriok Siege Sled, Duct Crawler, Kozilek's Pathfinder, Screeching Griffin, Shrewd Hatchling and Spin Engine print it.
pub fn target_creature_cant_block_this_creature_this_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(blocker) = crate::targets::object(g, item, 0) {
        g.add_effect(item.object, blocker, EffectKind::CantBlockAttacker(item.object), Duration::EndOfTurn);
    }
    Ok(())
}

/// The delayed body of `DESTROY_IT_IF_IT_DIDNT_ATTACK` (CR 701.8): destroy the creature unless it attacked this turn. Arcum's
/// Whistle words its clause differently and declares this body with its own text.
pub fn destroy_if_it_didnt_attack(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Target::Object(creature) = item.subject
        && !g.history().attacked_this_turn(creature)
    {
        g.destroy(creature);
    }
    Ok(())
}

/// "Destroy it at the beginning of the next end step if it didn't attack this turn" (CR 603.7, 701.8): the card's `delayed`
/// ability number 0, set up by `must_attack_and_destroy_if_it_doesnt`. Nettling Imp and Norritt print it; Arcum's Whistle words it its own way.
pub const DESTROY_IT_IF_IT_DIDNT_ATTACK: AbilityDef =
    delayed_trigger(destroy_if_it_didnt_attack, "Destroy it at the beginning of the next end step if it didn't attack this turn.");

/// "That creature attacks this turn if able. Destroy it at the beginning of the next end step if it didn't attack this turn"
/// (CR 508.1d, 603.7) about `creature`: starts `MUST_ATTACK_THIS_TURN` (lasting rule 0) and sets up
/// `DESTROY_IT_IF_IT_DIDNT_ATTACK` (delayed ability 0). Nettling Imp and Norritt print it; Arcum's Whistle words it its own way.
pub fn must_attack_and_destroy_if_it_doesnt(g: &mut dyn Game, item: &StackItem, creature: ObjectId) {
    g.add_lasting_rule(item, 0, Target::Object(creature), Duration::EndOfTurn);
    g.end_sentence();
    crate::delayed::at_next_end_step(g, item, 0, Target::Object(creature));
}

/// The question of `may_deal_its_power_to_target_creature_then_assign_no_combat_damage`, asked as its ability resolves (CR 118.12).
const DEAL_ITS_POWER_TO_TARGET_CREATURE: Question = Question::new(
    "DealDamage",
    "have this creature deal damage equal to its power to target creature?",
    "If you do, it assigns no combat damage this turn",
    "Deal damage",
    "Don't",
)
.no_default();

/// "You may have it deal damage equal to its power to target creature. If you do, this creature assigns no combat damage this turn."
/// (CR 118.12, 120.3, 510.1a, 608.2h): the choice is asked as the ability resolves, and the damage is its power then, or the power it
/// last had if it has left the battlefield (CR 113.7a); a power of zero or less deals none (CR 120.8). Choosing it, whatever the damage
/// then does, stops the creature assigning combat damage this turn (CR 118.12: the choice counts). Dwarven Vigilantes and Laccolith
/// Warrior, Whelp, Titan and Grunt print it; the trigger is the card's own (`this_attacks_and_isnt_blocked` or `this_becomes_blocked`).
pub fn may_deal_its_power_to_target_creature_then_assign_no_combat_damage(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if crate::effects::ask_may(g, item.controller, item.object, Purpose::Ask(&DEAL_ITS_POWER_TO_TARGET_CREATURE))? {
        let power = crate::targets::power_or_last_known(g, item.object).max(0) as u32;
        crate::damage_target(g, item, 0, power);
        g.end_sentence();
        instruction(g, |g| {
            g.add_effect(item.object, item.object, EffectKind::NoCombatDamageAssignment, Duration::EndOfTurn);
        });
    }
    Ok(())
}

/// "The player or planeswalker it's attacking" (CR 508.5): what `attacker` attacks now, or, once it is no longer attacking, what it was
/// attacking before it was removed from combat (the last declaration or assignment of its target). `Target::None` if it was attacking
/// nothing or never attacked. Read by the ability as it resolves (CR 608.2h).
pub fn attacked_target(q: &dyn Query, attacker: ObjectId) -> Target {
    if let Some(now) = q.state().attackers.iter().find(|a| a.id == attacker) {
        return now.target;
    }
    q.history()
        .all()
        .iter()
        .rev()
        .find_map(|r| match r.event {
            Event::Attacks { attacker: a, defender, .. } | Event::AttackAssigned { attacker: a, defender, .. } if a == attacker => Some(defender),
            _ => None,
        })
        .unwrap_or(Target::None)
}

/// "[This creature] deals N damage to the player or planeswalker it's attacking" (CR 120.3, 508.5, 310.9b): `attacked` is what the
/// creature attacks, as `attacked_target` gives it. A player is dealt the damage; a planeswalker is, as long as it still is one (see
/// `Query::chars`), and a battle is not (CR 310.9b), so nothing is dealt to it. Myr Battlesphere, Scorch Spitter, Rakdos Roustabout and Hellrider
/// print it: a trigger of the creature's own attack carries its defender (`THIS_ATTACKS_DEFENDER`), the others read `attacked_target`.
pub fn damage_the_player_or_planeswalker_attacked(g: &mut dyn Game, source: ObjectId, attacked: Target, amount: u32) {
    let hit = match attacked {
        Target::Player(p) => Some(Target::Player(p)),
        Target::Object(id) if crate::targets::permanent(g, id) && g.chars(id).is(CardType::Planeswalker) => Some(Target::Object(id)),
        _ => None,
    };
    if let Some(target) = hit {
        g.damage(source, target, amount);
    }
}

/// "[This permanent] deals 1 damage to the player or planeswalker [that creature is] attacking" for a trigger about the creature that
/// attacked (`StackItem::subject`): the ability's source deals the damage, to what that creature is attacking as the ability resolves,
/// or was attacking last if it has left combat (`attacked_target`, CR 508.5, 608.2h). Cavalcade of Calamity, Raid Bombardment and
/// Hellrider print it.
pub fn creature_deals_to_what_it_attacks(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Target::Object(attacker) = item.subject {
        let attacked = attacked_target(g, attacker);
        damage_the_player_or_planeswalker_attacked(g, item.object, attacked, 1);
    }
    Ok(())
}

/// "Whenever one or more creatures attack, ... those creatures" (CR 508.1m, 603.2): the creatures declared as attackers, fixed as the
/// ability triggers (`TriggeredDef::members_of`, read back with `Game::event_objects`), so one put onto the battlefield attacking
/// afterwards is not among them (CR 508.4) and one removed from combat still is. Champions from Beyond and Lightmine Field print it.
pub fn declared_attackers(q: &dyn Query, _: Target) -> Vec<ObjectId> {
    q.state().attackers.iter().map(|a| a.id).collect()
}

/// "Choose target [compel target]. That creature attacks this turn if able. Destroy it at the beginning of the next end step if
/// it didn't attack this turn." as an ability's effect, over `COMPEL_TARGET`. Nettling Imp and Norritt print it.
pub fn compel(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = crate::targets::object(g, item, 0) else { return Ok(()) };
    must_attack_and_destroy_if_it_doesnt(g, item, creature);
    Ok(())
}

/// "At the beginning of combat on your turn, choose an opponent at random. This creature attacks that player this combat if able"
/// (CR 508.1d): the opponent is chosen as the trigger resolves, and the forced attack lasts for this combat only. With no
/// opponent there is nothing to choose. Knight Rampager and Ruhan of the Fomori print it.
pub fn attack_a_random_opponent_this_combat(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let opponents: Vec<PlayerId> = g.state().opponents(item.controller).collect();
    if let Some(chosen) = crate::library::random_of(g, &opponents) {
        g.add_effect(item.object, item.object, EffectKind::MustAttackAt(Target::Player(chosen)), Duration::EndOfCombat);
    }
    Ok(())
}

/// The creatures of the player whose turn it is, as the `applies` of a `CantAttackYou` or `CantAttackYourPermanentsOfType` rule: "they can't attack you" about that
/// player (CR 508.1c), whose attack it is, so a rule that ends with their combat or their turn is about nobody else.
/// Champions of Minas Tirith, Unstable Glyphbridge's Sandswirl Wanderglyph and Willie Lumpkin, Postman print it, and Jace, Multiverse
/// Architect does about Jaces.
pub fn creature_of_the_active_player(q: &dyn Query, _: &Asker, _: Target, id: ObjectId) -> bool {
    q.chars(id).is(CardType::Creature) && q.controller(id) == q.state().turn.active
}

/// "Reveal cards from the top of your library until you reveal a creature card. Put that card onto the battlefield tapped and attacking
/// and the rest on the bottom of your library in a random order" (CR 701.20, 508.4, 401.4): the creature enters attacking what its
/// controller chooses (`choose_attack_target`), or is put onto the battlefield tapped if there is nothing to attack. Raph & Mikey,
/// Troublemakers and Fireflux Squad print it.
pub fn reveal_creature_onto_battlefield_attacking(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let (creature, revealed) = crate::library::reveal_until(g, you, &|q, card| q.chars(card).is(CardType::Creature));
    if creature.is_none() && revealed.is_empty() {
        return Ok(());
    }
    if let Some(card) = creature {
        match choose_attack_target(g, you, item.object)? {
            Some(defender) => {
                g.put_onto_battlefield_attacking(card, you, defender, &[])?;
            }
            None => {
                g.put_onto_battlefield(card, you, true)?;
            }
        }
    }
    g.bottom_in_random_order(you, &revealed);
    Ok(())
}
