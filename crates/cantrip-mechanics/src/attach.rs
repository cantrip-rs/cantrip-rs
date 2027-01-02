//! Equipment and Auras (CR 301.5, 303.4): the equip ability and the "attached object" a static ability affects.

use cantrip_api::{select as api_select, *};

use crate::{choose, library, select, targets};

/// "That player attaches this Aura to a land of their choice" (Steam Vines, `count` exactly one) and "That land's controller may
/// attach this Aura to a land of their choice" (Kudzu, `count` up to one): `player` chooses among the lands on the battlefield
/// this Aura may enchant (CR 303.4d, 701.3a) and it is attached to the one chosen. With none to choose, it stays unattached,
/// and state-based actions put it into its owner's graveyard (CR 704.5m).
pub fn attach_to_a_land_of_their_choice(g: &mut dyn Game, item: &StackItem, player: PlayerId, count: select::Count) -> Result<(), Suspend> {
    let aura = item.object;
    if !g.is_on_battlefield(aura) {
        return Ok(());
    }
    let mut lands = g.state().battlefield().to_vec();
    lands.retain(|&land| g.chars(land).is(CardType::Land) && g.can_attach_to(aura, land));
    if let Some(&host) = choose::select(g, player, aura, Purpose::Choose, lands, select::land_cards(count))?.first() {
        instruction(g, |g| {
            g.attach(aura, host);
        });
        g.end_sentence();
    }
    Ok(())
}

/// The creature each of `auras` will enter attached to, chosen by `chooser` as the effect resolves, not targeting, among
/// `creatures` (CR 303.4f, 303.4i): each Aura in order takes one it could enchant as it enters under `chooser` (`Game::
/// could_enter_attached`), asked only where there is more than one, and judged for all of them before any has moved, so none
/// enchants another entering with it. An Aura with none is left out and stays where it is. The result is what
/// `Game::put_all_onto_battlefield_attached` takes. Storm Herald ("attached to creatures you control") and Retether ("only
/// creatures can be enchanted this way") print it.
pub fn choose_a_creature_for_each(
    g: &mut dyn Game,
    chooser: PlayerId,
    auras: &[ObjectId],
    creatures: &[ObjectId],
) -> Result<Vec<(ObjectId, PlayerId, ObjectId)>, Suspend> {
    let mut entering = Vec::new();
    for &aura in auras {
        // The Aura names the question, as the core's own Aura-host choice does, so that with several chosen the player knows which one
        // this creature is for; `Choose` captions it "<Aura>: choose a creature", where `Attach` would read as if the creature were attached.
        let hosts: Vec<ObjectId> = creatures.iter().copied().filter(|&host| g.could_enter_attached(aura, chooser, host)).collect();
        if let Some(&host) = choose::select(g, chooser, aura, Purpose::Choose, hosts, select::creature_permanents(select::exactly(1)))?.first() {
            entering.push((aura, chooser, host));
        }
    }
    Ok(entering)
}

/// "Attach this to target creature you control": the effect of equip, and of an attach ability at any speed.
pub fn attach_to_target(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if g.target_legal(item, 0)
        && let Target::Object(creature) = item.target(0)
    {
        g.attach(item.object, creature);
    }
    Ok(())
}

/// "Attach it to target creature you control. Untap that creature": the creature is the target, so it untaps even if the Equipment
/// has left the battlefield by now and is not attached (CR 701.3b); a target no longer legal means the ability does nothing (CR
/// 608.2b). Super Suit and Galadhrim Bow print it.
pub fn attach_to_target_and_untap_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = crate::targets::object(g, item, 0) else { return Ok(()) };
    g.attach(item.object, creature);
    g.end_sentence();
    g.untap(creature);
    Ok(())
}

/// "Attach [first target] to [second target]" (CR 701.3a): both targets still legal as it resolves, the first is attached to
/// the second; it does nothing if either was not chosen (an "up to one") or has become illegal (CR 608.2b), and an
/// Equipment that cannot be attached to that creature stays where it is (CR 701.3b). Raubahn, Bull of Ala Mhigo and Iron Hills
/// Stalwart print it.
pub fn attach_first_target_to_second(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(attachment) = targets::object(g, item, 0)
        && let Some(host) = targets::object(g, item, 1)
    {
        g.attach(attachment, host);
    }
    Ok(())
}

fn aura_attached_to_a_creature_filter(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if targets::permanent(q, id)
        && q.chars(id).has_subtype(q.words(asker.source).subtype(Subtype::Aura))
        && q.attached_to(id).is_some_and(|host| q.chars(host).is(CardType::Creature)))
}
/// "Target Aura attached to a creature" (CR 115.1, 303.4b), whoever controls either. Crown of the Ages and Autumn-Tail, Kitsune Sage
/// print it.
pub const AURA_ATTACHED_TO_A_CREATURE: TargetSpec = target(aura_attached_to_a_creature_filter);

fn another_creature_it_can_enchant(q: &dyn Query, choice: &api_select::Choice, aura: u32) -> api_select::Verdict {
    let aura = ObjectId(aura);
    api_select::Verdict::each(choice, |host| {
        is_live(q, aura) && q.attached_to(aura) != Some(host) && q.chars(host).is(CardType::Creature) && q.can_attach_to(aura, host)
    })
}

/// "Attach target Aura attached to a creature to another creature" (CR 608.2d, 701.3a): only the Aura is a target. Its host-to-be, a
/// creature other than the one it is attached to that it can legally enchant, is chosen by the ability's controller as it resolves, so
/// one with hexproof may be; with none the Aura stays where it is. Crown of the Ages and Autumn-Tail, Kitsune Sage print it.
pub fn attach_target_aura_to_another_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(aura) = targets::object(g, item, 0) else { return Ok(()) };
    let candidates = g.state().battlefield().to_vec();
    let rule = select::Selection::new(select::as_many_as_can(1))
        .with(select::part(&(another_creature_it_can_enchant as api_select::SelectFn), aura.0, ""))
        .called("other creature");
    if let Some(&host) = choose::select(g, item.controller, item.object, Purpose::Choose, candidates, rule)?.first() {
        instruction(g, |g| {
            g.attach(aura, host);
        });
    }
    Ok(())
}

/// "Return this card from your graveyard to the battlefield attached to target [creature]" (CR 303.4i, 400.7): an Aura card put onto
/// the battlefield under its owner's control attached to the ability's first target, which is not chosen by the Aura's controller
/// (CR 303.4f) but must be a legal object for it to enchant, or it stays in the graveyard. It does nothing if the target is no
/// longer legal (CR 608.2b) or the card has left the graveyard (CR 400.7). Eagle's Rescue and Gryff's Boon print it.
pub fn return_this_to_the_battlefield_attached_to_first_target(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(host) = targets::object(g, item, 0)
        && is_live(g, item.object)
    {
        g.put_onto_battlefield_attached(item.object, item.controller, host)?;
    }
    Ok(())
}

/// Equip [cost] (CR 702.6a): "[cost]: Attach this to target creature you control. Activate only as a sorcery."
/// `text` is the ability's text, which a scenario's `Ability:` matches. Umezawa's Jitte and Lavaspur Boots print it.
pub const fn equip(mana: ManaCost, text: &'static str) -> AbilityDef {
    equip_cost(Cost::mana(mana), text)
}

/// Equip with any cost (CR 702.6a): "Equip\u{2014}Pay 3 life" (Dark Knight's Greatsword) and "Equip\u{2014}Sacrifice a creature"
/// (Dissection Tools). Chain `.once_each_turn()` where the card limits it.
pub const fn equip_cost(cost: Cost, text: &'static str) -> AbilityDef {
    ability(cost, attach_to_target, text).sorcery_speed().targets(&[targets::CREATURE_YOU_CONTROL]).equip()
}

/// Equip whose cost is a choice between ways of paying it (CR 702.6a; 601.2b by way of 602.2b): "Equip—Pay {3} or discard a
/// card" (Bloodthorn Flail) is one equip ability whose [cost] is one of `ways`, chosen as it is activated
/// (`ActivatedDef::cost_choice`). A way may be mana (`cost("{3}")`), which is part of the total the cost changes meet.
pub const fn equip_one_of(ways: &'static [ExtraCost], text: &'static str) -> AbilityDef {
    equip_cost(Cost::NONE, text).pay_one_of(ways)
}

/// Equip [quality] [cost] (CR 702.6a): "[cost]: Attach this to target [quality] creature you control. Equip only as a sorcery."
/// `creature` is the one target slot: the creature, its quality and "you control" included. Wrecking Ball Arm's "Equip legendary creature {3}" and
/// Mjölnir's "Equip worthy {1}" print it.
pub const fn equip_quality(mana: ManaCost, creature: &'static [TargetSpec], text: &'static str) -> AbilityDef {
    ability(Cost::mana(mana), attach_to_target, text).sorcery_speed().targets(creature).equip()
}

/// Equip planeswalker [cost], a variant of equip (CR 702.6e): "[Cost]: Attach this permanent to target planeswalker you control as though
/// that planeswalker were a creature. Activate only as a sorcery." (Luxior, Giada's Gift's ruling). One that is still no creature
/// once it is attached loses it as a state-based action (CR 704.5n).
pub const fn equip_planeswalker(mana: ManaCost, text: &'static str) -> AbilityDef {
    ability(Cost::mana(mana), attach_to_target_as_though_a_creature, text).sorcery_speed().targets(&[targets::PLANESWALKER_YOU_CONTROL]).equip()
}

fn attach_to_target_as_though_a_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(planeswalker) = targets::object(g, item, 0) {
        g.attach_as_though_to_a_creature(item.object, planeswalker);
    }
    Ok(())
}

/// "Equip abilities you activate that target this creature cost {N} less to activate" (CR 601.2f, 602.2b): a static
/// ability of the creature, read with the targets announced for the equip ability (the total cost is determined after
/// them, CR 601.2c), taking off generic mana only (CR 118.7a: an equip cost of {G} is not reduced) and never below
/// {0}. Any equip ability, a variant with a restriction ("equip legendary creature") too; reconfigure is not one.
/// Dwarven Mauler and Helitrooper ({2}), Fervent Champion ({3}).
pub fn equip_targeting_this_costs_less<const N: u8>(q: &dyn Query, source: ObjectId, player: PlayerId, costed: Costed, targets: &[Target]) -> CostDelta {
    let Costed::Ability(_, ability, _) = costed else { return CostDelta::NONE };
    let equip = q.activated_ability(ability).is_some_and(|d| d.equip);
    if equip && player == q.controller(source) && targets.contains(&Target::Object(source)) {
        CostDelta::less(N as u32)
    } else {
        CostDelta::NONE
    }
}

/// "You may attach that Equipment to target creature you control" (CR 701.3a), for a trigger that fired about the Equipment
/// (`Fired::about`) and targets a creature: nothing if the Equipment has left the battlefield (a new object, CR 400.7); a creature that is no longer a legal
/// target leaves the ability to do nothing (CR 608.2b); the choice is made as the ability resolves. Hammer of Nazahn and
/// Sigarda's Aid print it.
pub fn may_attach_that_equipment(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(that) = item.subject else { return Ok(()) };
    if !targets::permanent(g, that) {
        return Ok(());
    }
    let Target::Object(creature) = item.target(0) else { return Ok(()) };
    if crate::effects::ask_may(g, item.controller, that, Purpose::Attach)? {
        g.attach(that, creature);
    }
    Ok(())
}

/// "You may attach this Equipment to it" (CR 701.3a) for an `equipment` and the `creature` the ability is about: the choice is
/// made as the ability resolves, and nothing is asked when the Equipment or the creature has left the battlefield (a new
/// object, CR 400.7) or the creature is no longer a creature, since it could not be attached (CR 301.5c, 701.3b). An Aura is
/// attached the same way: Shielded by Faith's "you may attach this Aura to that creature" (one that can't legally enchant it
/// stays where it is, CR 701.3b). `purpose`
/// words the question. Doc Ock's Tentacles and Cori-Steel Cutter print it.
pub fn may_attach_to(g: &mut dyn Game, player: PlayerId, equipment: ObjectId, creature: ObjectId, purpose: Purpose) -> Result<(), Suspend> {
    if is_live(g, equipment)
        && g.is_on_battlefield(equipment)
        && is_live(g, creature)
        && g.is_on_battlefield(creature)
        && g.chars(creature).is(CardType::Creature)
        && crate::effects::ask_may(g, player, equipment, purpose)?
    {
        g.attach(equipment, creature);
    }
    Ok(())
}

/// "You may attach this Equipment to it" (CR 701.3a) as a trigger's effect, "it" the permanent the trigger is about: `may_attach_to`
/// for the ability's controller, this Equipment and that creature. Doc Ock's Tentacles, Quintessential Katana, Cloak and Dagger,
/// Diviner's Wand, Dredging Claw, Hero's Blade, Thornbite Staff and Sword of the Squeak print it, and Shielded by Faith's "attach
/// this Aura to that creature".
pub fn may_attach_to_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(creature) = item.subject else { return Ok(()) };
    may_attach_to(g, item.controller, item.object, creature, Purpose::Attach)
}

/// "Whenever an Equipment you control enters" (CR 603.6a): the entering Equipment is what the trigger is about. Sigarda's Aid
/// prints it (Hammer of Nazahn's reads "this or another", so it has a matcher of its own).
pub fn equipment_you_control_enters(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { new, to, .. }
            if to.is(ZoneKind::Battlefield) && q.controller(*new) == q.controller(source) && q.chars(*new).has_subtype(Subtype::Equipment) =>
        {
            Fired::about(Target::Object(*new))
        }
        _ => None,
    }
}

/// The Equipment `player` controls (CR 301.5), through the layers. The Lonely Mountain counts them, Battlefield
/// Improvisation chooses among them and "target Equipment you control" (`targets::EQUIPMENT_YOU_CONTROL`) is judged by it. Dwalin Weaponmaster too.
pub fn equipment_controlled(q: &dyn Query, player: PlayerId) -> Vec<ObjectId> {
    q.permanents_of(player).into_iter().filter(|&id| q.chars(id).has_subtype(Subtype::Equipment)).collect()
}

/// "You may attach an Equipment you control to `creature`" (CR 701.3a): made as the effect resolves, one or none of the Equipment
/// `player` controls then. Nothing is asked when the creature is no longer the object it was on the battlefield (CR 400.7) or
/// there is no Equipment, and one that cannot be attached to it stays where it is (CR 701.3b). Winter Soldier, Icy Assassin and
/// Yuffie, Materia Hunter print it.
pub fn may_attach_an_equipment_you_control_to(g: &mut dyn Game, player: PlayerId, source: ObjectId, creature: ObjectId) -> Result<(), Suspend> {
    if !targets::permanent(g, creature) {
        return Ok(());
    }
    let equipment = equipment_controlled(g, player);
    let chosen = choose::select(g, player, source, Purpose::Attach, equipment, select::cards(select::up_to(1)).called("Equipment"))?;
    if let Some(&equipment) = chosen.first() {
        g.attach(equipment, creature);
    }
    Ok(())
}

/// "If an Equipment is put onto the battlefield this way, you may attach it to a creature you control" (CR 701.3a, 608.2d): of
/// `entered`, the permanent just put there, if it is an Equipment still on the battlefield. `player` chooses up to one creature it
/// can be attached to among those they control, not targeting; with none, nobody is asked. Equipment is the word of `source`'s text
/// (CR 612.2). Armored Skyhunter and Vault 101: Birthday Party print it.
pub fn may_attach_entered_equipment_to_a_creature(g: &mut dyn Game, player: PlayerId, source: ObjectId, entered: ObjectId) -> Result<(), Suspend> {
    let equipment = g.words(source).subtype(Subtype::Equipment);
    if !g.is_on_battlefield(entered) || !g.chars(entered).has_subtype(equipment) {
        return Ok(());
    }
    let hosts: Vec<ObjectId> =
        g.permanents_of(player).into_iter().filter(|&id| g.chars(id).is(CardType::Creature) && g.can_attach(entered, id)).collect();
    if hosts.is_empty() {
        return Ok(());
    }
    let rule = select::cards(select::up_to(1)).called("creature");
    if let Some(&host) = choose::select(g, player, source, Purpose::Attach, hosts, rule)?.first() {
        g.attach(entered, host);
    }
    Ok(())
}

/// "Create a [`token`]. You may attach an Equipment you control to it." (CR 111.1, 701.3a): to each token made, should a replacement
/// make more than one. Nahiri, Heir of the Ancients and Nahiri, the Lithomancer print it.
pub fn create_a_token_and_may_equip_it(g: &mut dyn Game, item: &StackItem, token: &'static CardDef) -> Result<(), Suspend> {
    let created = crate::tokens::create(g, item.controller, token, 1)?;
    g.end_sentence();
    for token in created {
        may_attach_an_equipment_you_control_to(g, item.controller, item.object, token)?;
    }
    Ok(())
}

/// "You may attach any number of Equipment you control to `creature`." "Any number" is a choice of Equipment, none included
/// (CR 701.3a): made as the effect resolves, from the Equipment `player` controls then, and attached together (`attach_together`). One
/// that cannot be attached to the creature stays where it is (CR 701.3b). Battlefield Improvisation and Beatrix, Loyal General
/// ask it.
pub fn attach_any_number_of_equipment_to(g: &mut dyn Game, player: PlayerId, source: ObjectId, creature: ObjectId) -> Result<(), Suspend> {
    let equipment = equipment_controlled(g, player);
    let chosen = choose::select(g, player, source, Purpose::Attach, equipment, select::cards(select::ANY_NUMBER))?;
    attach_together(g, &chosen, creature)?;
    Ok(())
}

/// "Attach [those Equipment] to `host`" as one instruction (CR 701.3a): they become attached at once, so the order of their new
/// timestamps is the rules' and their controllers' (CR 613.7m, `Game::timestamp_order`), and none keeps another off (`Game::attach_all`). One that cannot be attached to it stays
/// where it is (CR 701.3b). Returns whether any became attached ("when one or more Equipment become attached this way").
/// Super-Soldier Serum and Thorin, Mountain King print it of targets, Battlefield Improvisation of Equipment chosen.
pub fn attach_together(g: &mut dyn Game, attachments: &[ObjectId], host: ObjectId) -> Result<bool, Suspend> {
    let attaching: Vec<(ObjectId, ObjectId)> = g.timestamp_order(attachments, NewTimestamp::Attached(host))?.into_iter().map(|attachment| (attachment, host)).collect();
    Ok(g.attach_all(&attaching))
}

/// "Create [an Equipment token]. Attach it to [this creature]" (CR 111.1, 701.3a), its name in the text being this creature: what the
/// effect says of the token is true of each one it makes, should a replacement make more (Parallel Lives' 2023-09-01 and
/// Chatterfang's 2021-06-18 rulings), so every Equipment made is attached, together (`attach_together`). A token of another kind made
/// beside it is no Equipment and stays where it is, and none is attached once this creature has left (CR 701.3b, 400.7).
/// U.S.Agent, John Walker and Gwyndala, the Progeny print it.
pub fn create_equipment_attached_to_this(g: &mut dyn Game, item: &StackItem, equipment: &'static CardDef) -> Result<(), Suspend> {
    let made = crate::tokens::create(g, item.controller, equipment, 1)?;
    g.end_sentence();
    if !targets::permanent(g, item.object) {
        return Ok(());
    }
    let equipment: Vec<ObjectId> = made.into_iter().filter(|&token| targets::permanent(g, token) && g.chars(token).has_subtype(Subtype::Equipment)).collect();
    attach_together(g, &equipment, item.object)?;
    Ok(())
}

/// "The Curses attached to [a player]" (CR 303.4, 205.3h), whoever controls them, as the game is now. Curse of Thirst and Curse of
/// Surveillance count them, and Curse of Misfortunes finds one with another name.
pub fn curses_attached_to(q: &dyn Query, player: PlayerId) -> Vec<ObjectId> {
    let state = q.state();
    state.battlefield().iter().copied().filter(|&id| state.obj(id).attached_player == Some(player) && q.chars(id).has_subtype(Subtype::Curse)).collect()
}

/// The Equipment attached to `creature` (CR 301.5a, 301.5c), through the layers, whoever controls them: those permanents on the
/// battlefield that are Equipment and attached to it. Light of Judgment chooses among them. An ability that asks it of a permanent
/// that may have left by then asks `equipment_last_attached_to`.
pub fn equipment_attached_to(q: &dyn Query, creature: ObjectId) -> Vec<ObjectId> {
    q.state().battlefield().iter().copied().filter(|&id| q.attached_to(id) == Some(creature) && q.chars(id).has_subtype(Subtype::Equipment)).collect()
}

/// "Destroy all Auras attached to [those permanents]" (CR 701.8a, 608.2c): every Aura on the battlefield attached to one of `hosts`
/// as the effect is carried out, whoever controls it, destroyed at once. The subtype is read through the words of the text of
/// `item`'s source (CR 612.2). Hakim, Loreweaver, Street Sweeper and Treefolk Mystic print it.
pub fn destroy_all_auras_attached_to(g: &mut dyn Game, item: &StackItem, hosts: &[ObjectId]) {
    let aura = g.words(item.object).subtype(Subtype::Aura);
    let attached = |&id: &ObjectId| g.obj(id).attached_to.is_some_and(|host| hosts.contains(&host)) && g.chars(id).has_subtype(aura);
    let auras: Vec<ObjectId> = g.state().battlefield().iter().copied().filter(attached).collect();
    g.destroy_all(&auras);
}

/// "Enchanted or equipped" (CR 303.4b, 301.5a): an Aura or an Equipment is attached to `permanent`, whoever controls it. Asked by
/// a look-back ability (CR 603.10a), `q` is the game as it was just before the event, so what left together with the permanent
/// counts and what had left it earlier does not. Koll, the Forgemaster and Reyav, Master Smith print it.
pub fn is_enchanted_or_equipped(q: &dyn Query, permanent: ObjectId) -> bool {
    attachments_of(q, permanent).any(|id| {
        let chars = q.chars(id);
        chars.has_subtype(Subtype::Aura) || chars.has_subtype(Subtype::Equipment)
    })
}

/// "An equipped creature [dies]" (CR 301.5a, 603.10a): `is_enchanted_or_equipped` of Equipment alone. Asked by a look-back ability,
/// `q` is the game as it was just before the event, so Equipment that left together with the creature counts, and Equipment that
/// stayed behind does too, which `is_equipped`, reading the battlefield as it is now, does not see. Stone Haven Outfitter and Rhuk,
/// Hexgold Nabber print it.
pub fn was_equipped(q: &dyn Query, permanent: ObjectId) -> bool {
    attachments_of(q, permanent).any(|id| q.chars(id).has_subtype(Subtype::Equipment))
}

/// The permanents attached to `permanent`, whoever controls them, of the battlefield as `q` has it: a look-back ability's `q`
/// (CR 603.10a) has those just before the event, which `GameState::battlefield` does not.
pub(crate) fn attachments_of<'a>(q: &'a dyn Query, permanent: ObjectId) -> impl Iterator<Item = ObjectId> + 'a {
    q.state().seats().flat_map(move |p| q.permanents_of(p)).filter(move |&id| q.attached_to(id) == Some(permanent))
}

/// "All Auras attached to [it]" (CR 303.4, 205.3h), through the layers, whoever controls them: those permanents on the battlefield
/// that are Auras and attached to `permanent`, a creature with bestow that is an Aura now among them. "Aura" is read through the
/// words of `source`, the spell or ability that says it (CR 612.1). Silence the Believers and `exile_with_its_auras` exile
/// them with the creature, Gauntlets of Chaos destroys them.
pub fn auras_attached_to(q: &dyn Query, source: ObjectId, permanent: ObjectId) -> Vec<ObjectId> {
    let aura = q.words(source).subtype(Subtype::Aura);
    attachments_of(q, permanent).filter(|&id| q.chars(id).has_subtype(aura)).collect()
}

/// "Exile [a creature] and all Auras attached to it" for an effect that returns them later (CR 406.2, 101.4): the creature and every
/// Aura attached to it, whoever controls it, are exiled together. Gives back what a delayed ability is to carry
/// (`return_exiled_with_its_auras`): the creature as it was, whose card or cards in exile it finds then, then the Aura cards that
/// reached exile, every card of a merged Aura among them. Tawnos's Coffin and Flickerform print it.
pub fn exile_with_its_auras(g: &mut dyn Game, source: ObjectId, creature: ObjectId) -> Vec<ObjectId> {
    let auras = auras_attached_to(g, source, creature);
    let mut exiling = vec![creature];
    exiling.extend(&auras);
    g.exile_all(&exiling);
    let mut carried = vec![creature];
    carried.extend(auras.iter().flat_map(|&a| g.found_all_after_move(a)).filter(|&card| library::is_still_exiled(g, card)));
    carried
}

/// "Return that card to the battlefield under its owner's control. If you do, return the other cards exiled this way to the
/// battlefield under their owners' control attached to that creature", of what `exile_with_its_auras` gave the delayed ability to
/// carry. The creature's card, if it is still in exile (CR 603.7c, 400.7) - every card of a merged creature, each the same way (CR
/// 731.3c); a token has ceased to exist (CR 111.7) - enters `tapped` or not with the counters `with`, whatever it is now. Only if
/// one did, the other exiled cards still in exile follow under their owners' control, all at once, each attached to it. With several
/// returned permanents an Aura could enchant, its controller chooses which (CR 303.4d), each owner as theirs enters, the active
/// player first (CR 101.4, 101.4b). One no returned permanent can hold is named one anyway and the move decides: an Aura stays
/// exiled (CR 303.4i), and anything else - a bestowed creature, which is no Aura in exile (CR 400.7, 702.103b) - enters unattached
/// (CR 303.4h).
pub fn return_exiled_with_its_auras(g: &mut dyn Game, item: &StackItem, tapped: bool, with: &[(CounterKind, i32)]) -> Result<(), Suspend> {
    let carried = g.event_objects(item).to_vec();
    let Some((&creature, auras)) = carried.split_first() else { return Ok(()) };
    let cards: Vec<(ObjectId, PlayerId, bool)> = g
        .found_all_after_move(creature)
        .into_iter()
        .filter(|&card| library::is_still_exiled(g, card))
        .map(|card| (card, g.obj(card).owner, tapped))
        .collect();
    let returned = g.put_all_onto_battlefield_with_counters(&cards, with)?;
    let hosts: Vec<ObjectId> = returned.into_iter().filter(|&p| g.is_on_battlefield(p)).collect();
    if hosts.is_empty() {
        return Ok(());
    }
    g.end_sentence();
    let apnap: Vec<PlayerId> = g.state().apnap().collect();
    let mut others = library::still_exiled(g, auras);
    others.sort_by_key(|&card| apnap.iter().position(|&p| p == g.obj(card).owner));
    let mut attaching = Vec::new();
    // Each owner chooses in turn knowing what those before chose (CR 101.4b), and the Auras enter together.
    g.choosing_in_turn(ChoicesTold::AsMade, &mut |g| {
        for &card in &others {
            let owner = g.obj(card).owner;
            let able: Vec<ObjectId> = hosts.iter().copied().filter(|&h| g.could_enter_attached(card, owner, h)).collect();
            // The one it may be attached to, its owner's pick of several, or - none being possible - any one for the move to judge.
            let chosen =
                if able.len() > 1 { choose::select(g, owner, card, Purpose::Attach, able, select::cards(select::exactly(1)))? } else { able };
            attaching.push((card, owner, chosen.first().copied().unwrap_or(hosts[0])));
        }
        Ok(())
    })?;
    g.put_all_onto_battlefield_attached(&attaching)?;
    Ok(())
}

/// The Equipment attached to `permanent` as an ability about it asks when it resolves (CR 608.2h, 113.7a): those attached now
/// while it is on the battlefield, or, once it has left, those that were as it last was there, wherever they have gone since:
/// the ones that left with it included, one that had moved or left before it not (`Event::Unattached::equipped_left`). A
/// permanent that is phased out does not exist (CR 702.26b), so nothing is seen attached to it. Shagrat, Loot Bearer and
/// Whiplash count them, Cloud, Midgar Mercenary asks whether there were any, and Zack Fair attaches one that is still there.
pub fn equipment_last_attached_to(q: &dyn Query, permanent: ObjectId) -> Vec<ObjectId> {
    if is_live(q, permanent) {
        return equipment_attached_to(q, permanent);
    }
    let unattached = q.history().select(EventQuery::kind(EventMask::UNATTACHED).object(permanent));
    unattached
        .filter_map(|r| match r.event {
            Event::Unattached { attachment, from, equipped_left: true, .. } if from == permanent => Some(attachment),
            _ => None,
        })
        .collect()
}

/// `equipment_last_attached_to` of the Auras and Equipment attached to `permanent` (CR 301.5, 303.4, 608.2h), each once, whoever
/// controls it (`Event::Unattached::enchanted_left` tells of the Auras). Wyleth, Soul of Steel and Animal Friend count them.
pub fn auras_and_equipment_last_attached_to(q: &dyn Query, permanent: ObjectId) -> Vec<ObjectId> {
    if is_live(q, permanent) {
        let counts = |id: &ObjectId| q.chars(*id).has_subtype(Subtype::Aura) || q.chars(*id).has_subtype(Subtype::Equipment);
        return attachments_of(q, permanent).filter(counts).collect();
    }
    let unattached = q.history().select(EventQuery::kind(EventMask::UNATTACHED).object(permanent));
    unattached
        .filter_map(|r| match r.event {
            Event::Unattached { attachment, from, equipped_left, enchanted_left } if from == permanent && (equipped_left || enchanted_left) => Some(attachment),
            _ => None,
        })
        .collect()
}

/// "The number of other creatures you control with a [subtype] attached to them" (CR 301.5, 205.3g): `controller`'s creatures
/// other than `except`, each with an Equipment of `subtype` attached to it, as the layers have them now. Combadge asks whether
/// there are any ("while you control another creature with a Communicator attached to it"), Starfleet Communicator how many.
pub fn other_creatures_with_equipment_of_subtype(q: &dyn Query, controller: PlayerId, except: ObjectId, subtype: Subtype) -> u32 {
    q.permanents_of(controller)
        .into_iter()
        .filter(|&id| {
            id != except
                && q.chars(id).is(CardType::Creature)
                && equipment_attached_to(q, id).into_iter().any(|equipment| q.chars(equipment).has_subtype(subtype))
        })
        .count() as u32
}

/// The Auras and Equipment attached to `host` (CR 301.5, 303.4), counted as the layers are worked out: every permanent on the battlefield
/// attached to it that is an Aura or an Equipment, judged on what the earlier layers made it (an animated Equipment still counts, one that
/// stopped being an Equipment does not), each once, whoever controls it. Kellan, the Fae-Blooded and With Great Power . . . count them.
pub fn auras_and_equipment_attached_to(view: &dyn LayerQuery, host: ObjectId) -> usize {
    view.state()
        .battlefield()
        .iter()
        .filter(|&&id| view.state().obj(id).attached_to == Some(host) && (view.chars(id).has_subtype(Subtype::Aura) || view.chars(id).has_subtype(Subtype::Equipment)))
        .count()
}

/// "+P/+T for each Aura and Equipment attached to [this creature]" (CR 613.4c, layer 7c), as a `Layer::PtModify` static on the host: the
/// count is `auras_and_equipment_attached_to`, worked out through the layers, so it follows each attach and each one that leaves. Kellan,
/// the Fae-Blooded (+1/+0 to the others) and Heavenly Blademaster (+1/+1) print it.
pub fn plus_pt_per_auras_and_equipment_attached_to<const P: i32, const T: i32>(view: &dyn LayerQuery, host: ObjectId, chars: &mut Chars) {
    let n = auras_and_equipment_attached_to(view, host) as i32;
    chars.power = chars.power.map(|v| v + P * n);
    chars.toughness = chars.toughness.map(|v| v + T * n);
}

/// The Equipment attached to `host` (CR 301.5), counted as the layers are worked out: every permanent on the battlefield attached to it
/// that the earlier layers leave an Equipment, whoever controls it. Golem-Skin Gauntlets and Winter Soldier, Icy Assassin count them.
pub fn equipment_count_attached_to(view: &dyn LayerQuery, host: ObjectId) -> usize {
    view.state().battlefield().iter().filter(|&&id| view.state().obj(id).attached_to == Some(host) && view.chars(id).has_subtype(Subtype::Equipment)).count()
}

/// "Equipped" (CR 301.5a): an Equipment is attached to `creature`, on the battlefield now. Swordsman, Sharp Scoundrel, Barret
/// Wallace and Item Shopkeep ask it.
pub fn is_equipped(q: &dyn Query, creature: ObjectId) -> bool {
    q.state().battlefield().iter().any(|&id| q.attached_to(id) == Some(creature) && q.chars(id).has_subtype(Subtype::Equipment))
}

/// "When this Aura enters, enchanted creature gains [a keyword] until end of turn" (CR 611.2a). The enchanted creature is the one the Aura
/// is attached to as the ability resolves, or, if the Aura has left the battlefield by then, the one it was attached to as it left
/// (CR 608.2h); an effect on a creature that has left does nothing (CR 400.7). "Equipped creature gains ..." is the same of an
/// Equipment. Super Speed (first strike), Aquitect's Defenses and Ring of Evos Isle (hexproof) print it.
pub fn enchanted_creature_gains_until_end_of_turn(g: &mut dyn Game, item: &StackItem, keyword: Keyword) {
    if let Some(enchanted) = g.obj(item.object).attached_to {
        crate::effects::gain_until_end_of_turn(g, item.object, enchanted, keyword);
    }
}

/// "Put a +1/+1 counter on enchanted creature" as an ability of the Aura (CR 122.1a, 303.4m, 608.2h): the creature the Aura is
/// attached to as the ability resolves, or, if the Aura has left the battlefield by then, the one it was attached to as it left
/// (CR 608.2h); a creature that has left gets nothing (CR 400.7). Daily Regimen and
/// Hydra's Growth print it.
pub fn plus_one_counter_on_enchanted_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(enchanted) = g.last_attached_to(item.object)
        && targets::permanent(g, enchanted)
    {
        g.add_counters(enchanted, CounterKind::PlusOne, 1);
    }
    Ok(())
}

/// "Put a -1/-1 counter on enchanted creature" as an ability of the Aura (CR 122.1a, 303.4m, 608.2h): of the creature
/// `plus_one_counter_on_enchanted_creature` reads. Glistening Oil and Biting Tether print it.
pub fn minus_one_counter_on_enchanted_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(enchanted) = g.last_attached_to(item.object)
        && targets::permanent(g, enchanted)
    {
        g.add_counters(enchanted, CounterKind::MinusOne, 1);
    }
    Ok(())
}

/// "At the beginning of your upkeep, put a +1/+1 counter on equipped creature if it's [color]." (CR 608.2c, 608.2h): an "if"
/// that follows the effect, so no intervening "if" (CR 603.4) - the colour is asked as the ability resolves, of the creature
/// the Equipment is attached to then, or, if the Equipment has left the battlefield, the one it was attached to as it left.
/// Nothing for a creature that has left (CR 400.7) or an Equipment attached to nothing. `COLOR` is `Color::Red as u8` and so
/// on, the word read through the Equipment's text (CR 612.2). Ring of Valkas (red), Ring of Evos Isle (blue) and Ring of
/// Xathrid (black) print it.
pub fn plus_one_counter_on_equipped_creature_if_it_is<const COLOR: u8>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let color = g.words(item.object).color(Color::ALL[COLOR as usize]);
    if let Some(creature) = g.last_attached_to(item.object)
        && targets::permanent(g, creature)
        && g.chars(creature).colors.has(color)
    {
        g.add_counters(creature, CounterKind::PlusOne, 1);
    }
    Ok(())
}

/// A static ability's `affects` for "equipped creature" and "enchanted creature" (CR 301.5, 303.4): exactly the
/// permanent the source is attached to.
pub fn attached_object(view: &dyn LayerQuery, source: ObjectId, affected: ObjectId, _: &Chars) -> bool {
    view.state().obj(source).attached_to == Some(affected)
}

/// A static ability's `affects` for "During your turn, equipped creature ..." (CR 604.1, 613.1f): the creature the Equipment is
/// attached to, only while the Equipment's controller is the active player (CR 102.1), asked again whenever characteristics are
/// computed. Dragoon's Lance and Quick-Draw Katana print it.
pub fn attached_object_during_your_turn(view: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    view.state().turn.active == view.state().obj(source).controller && attached_object(view, source, affected, so_far)
}

/// "Equipped creature ... can't be blocked" (CR 509.1b) as a `CardDef::block_rules` entry: no "has", so a rule of the
/// Equipment's, not an ability the creature gains (CR 113.1a). A creature that loses all its abilities is still under it
/// (CR 613.1f), and it is no ability of the creature's for anything that asks ("creatures with no abilities"). Cryptic Coat
/// and My Precious print it. It reads only what the source is attached to, so an Aura's "Enchanted creature can't be
/// blocked" is the same rule (Aqueous Form).
pub fn equipped_creature_cant_be_blocked(q: &dyn Query, source: ObjectId, _: ObjectId, attacker: ObjectId) -> bool {
    q.obj(source).attached_to != Some(attacker)
}

/// "All creatures able to block enchanted creature do so." (CR 509.1c) as a `CardDef::block_requirements` entry: a requirement on every
/// creature that the restrictions let block the creature this enchants - one able to block it, which is the core's to judge (CR
/// 509.1b: a tapped creature, one that can't block, or one its evasion keeps out is not able, the rulings). It gives no creature
/// the ability to block it (the ruling). The defending player obeys as many such requirements as any legal declaration could: with
/// menace, two creatures able to block it both must, and one alone need not. The Aura's rule, no ability of the creature. Lure and
/// Indrik Umbra print it.
pub fn creatures_able_to_block_enchanted_creature_do_so(q: &dyn Query, source: ObjectId, _: ObjectId, attacker: ObjectId) -> bool {
    q.attached_to(source) == Some(attacker)
}

/// "Enchanted creature can't block" (CR 509.1b) as a `CardDef::block_rules` entry: no "has", so a rule of the Aura's, not an
/// ability the creature gains (CR 113.1a). A creature that loses all its abilities is still under it (CR 613.1f). De-evolve,
/// Convulsing Licid, Sluggishness and Visions of Brutality print it.
pub fn enchanted_creature_cant_block(q: &dyn Query, source: ObjectId, blocker: ObjectId, _: ObjectId) -> bool {
    q.obj(source).attached_to != Some(blocker)
}

/// "As long as equipped creature is legendary" (CR 205.4, 613.1d) as `StaticDef::affects`: the creature this Equipment is attached to,
/// while its characteristics so far, as the earlier layers leave them (a legendary supertype granted in layer 4 counts), say it is
/// legendary. Champion's Helm, Hero's Heirloom and Gimli's Axe print it.
pub fn attached_creature_is_legendary(view: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    attached_object(view, source, affected, so_far) && so_far.supertypes.legendary
}

/// "As long as equipped creature is a Human" (CR 205.3m, 613.1d) as `StaticDef::affects`: the creature this Equipment is attached to,
/// while its characteristics so far, as the earlier layers leave them (a Human subtype granted in layer 4 counts), have that subtype.
/// "Human" is read through the words of the Equipment's text (CR 612.2). Butcher's Cleaver, Heavy Mattock and Harvest Hand's
/// Scrounged Scythe print it.
pub fn attached_creature_is_human(view: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    attached_object(view, source, affected, so_far) && so_far.has_subtype(view.words(source).subtype(Subtype::Human))
}

/// "As long as enchanted creature is [color]" (CR 303.4b, 105.2, 613.1e) as `StaticDef::affects`: the permanent the Aura is
/// attached to, while its characteristics so far, as the earlier layers leave them (a color set in layer 5 counts), include the
/// color `C` (a `Color` as `u8`). The color word is read through the words of the Aura's text (CR 612.2). Favor of the Overbeing
/// and Helm of the Ghastlord print it.
pub fn attached_creature_of_color<const C: u8>(view: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    attached_object(view, source, affected, so_far) && so_far.colors.has(view.words(source).color(Color::ALL[C as usize]))
}

/// The permanent the rule's source is attached to: what a `TargetingRule` of "enchanted [permanent]" names.
pub fn attached_to_source(view: &dyn LayerQuery, source: ObjectId, subject: ObjectId) -> bool {
    view.state().obj(source).attached_to == Some(subject)
}

fn targeting_spell(_: &dyn LayerQuery, _: ObjectId, by: &Asker, _: &Chars) -> bool {
    by.is_spell()
}

/// "Enchanted creature can't be the target of spells" (CR 115.1a, 604.1), a rule of the Aura rather than shroud granted
/// to its host. Activated and triggered abilities remain legal; the restriction follows the Aura's current attachment.
/// Anti-Magic Aura and Spectral Shield print it. Losing the host's abilities does not remove the Aura's rule.
pub const ENCHANTED_CANT_BE_TARGET_OF_SPELLS: TargetingRule = TargetingRule {
    kind: TargetingRuleKind::Forbid(targeting_spell), applies: attached_to_source,
};

fn controlled_by_an_opponent_of_the_source(view: &dyn LayerQuery, source: ObjectId, by: &Asker, _: &Chars) -> bool {
    by.controller != view.controller(source)
}

/// "Enchanted creature can't be the target of spells or abilities your opponents control" (CR 601.2c, 602.2b): "your" is the
/// Aura's controller, whoever controls the creature, so the creature's own controller may be shut out. It is no hexproof
/// (CR 702.11): what ignores hexproof does not lift it. A rule of the Aura's, not an ability of the creature. Canopy Cover and
/// Shielding Plax print it.
pub const ENCHANTED_CANT_BE_TARGET_OF_YOUR_OPPONENTS: TargetingRule =
    TargetingRule { kind: TargetingRuleKind::Forbid(controlled_by_an_opponent_of_the_source), applies: attached_to_source };

/// "Enchanted [permanent] can't be enchanted by other Auras" (CR 303.4) as a `CardDef::targeting_rules` entry
/// (`TargetingRuleKind::NoOtherAuras`): no "has", so a rule of the Aura's, not an ability the permanent gains (CR 113.1a) - a
/// permanent that loses all its abilities is still under it (CR 613.1f), and it ends as the Aura leaves or moves. Consecrate
/// Land and Anti-Magic Aura print it.
pub const ENCHANTED_NO_OTHER_AURAS: TargetingRule = TargetingRule { kind: TargetingRuleKind::NoOtherAuras, applies: attached_to_source };

/// "Enchanted creature can't attack" (CR 508.1c, 303.4) as a `CardDef::attack_rules` entry, asked of each creature that could be
/// declared an attacker: false for the one the Aura is attached to. It is a rule of the Aura's, no ability of the creature
/// (CR 113.1a), so a creature that loses all its abilities is still under it (CR 613.1f). Path to Redemption, Retro-Mutation,
/// Spiral into Solitude and Uneasy Alliance print it.
pub fn enchanted_creature_cant_attack(q: &dyn Query, asker: &Asker, attacker: ObjectId, _: Target) -> bool {
    q.obj(asker.source).attached_to != Some(attacker)
}

/// "Exile enchanted creature" (CR 701.13): the creature the Aura is attached to as the ability resolves, or, if the Aura has left
/// the battlefield by then (sacrificed for the cost), the one it was attached to as it left (CR 608.2h), exiled only if it is
/// still on the battlefield (CR 400.7). De-evolve, Path to Redemption, Spiral into Solitude and Uneasy Alliance print it.
pub fn exile_enchanted_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(creature) = g.obj(item.object).attached_to
        && targets::permanent(g, creature)
    {
        g.exile(creature);
    }
    Ok(())
}

/// "Enchanted creature phases out" and "Equipped creature phases out" (CR 702.26b): the creature the source is attached to as the
/// ability resolves, or, if the source has left the battlefield by then, the one it was attached to as it left (CR 608.2h), phased out
/// only if it is still on the battlefield (CR 400.7). What is attached to it, the source included, phases out with it, indirectly
/// (CR 702.26g). Vanishing and Robe of Stars print it.
pub fn attached_creature_phases_out(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(creature) = g.obj(item.object).attached_to
        && targets::permanent(g, creature)
    {
        g.phase_out(&[creature]);
    }
    Ok(())
}

/// "Destroy enchanted land" (CR 701.8a): the land the Aura is attached to as the ability resolves, or, if the Aura has left the
/// battlefield by then, the one it was attached to as it left (CR 608.2h), destroyed only if it is still on the battlefield
/// (CR 400.7). Orcish Mine and Pooling Venom print it.
pub fn destroy_enchanted_land(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(land) = g.obj(item.object).attached_to
        && targets::permanent(g, land)
    {
        g.destroy(land);
    }
    Ok(())
}

/// "When enchanted creature dies, return this card to its owner's hand" (CR 400.7f, 603.10a) as the effect of an ability about that
/// creature (`triggers::ATTACHED_CREATURE_DIES_ABOUT_IT`): the Aura has already gone to the graveyard as a state-based action once
/// the creature it enchanted died, so it is the card that became in that graveyard, found from the Aura as it was and the creature
/// (the ability's subject) it left with. It returns only if it is still in that graveyard as the ability resolves: one that has left
/// it since stays where it went. Angelic Destiny and Endless Evil print it.
pub fn return_this_aura_card_to_hand(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(creature) = item.subject else { return Ok(()) };
    let this = g.found_aura_after_enchanted_left(item.object, creature);
    g.return_to_hand(&this);
    Ok(())
}

/// "Enchanted creature" / "equipped creature" as a rule of the source's own that is no ability of the creature (CR 113.1a,
/// 301.5, 303.4): the `CardDef::untap_bans`, `cant_become_untapped`, `sacrifice_bans`, `face_up_bans`, `suspect_bans`,
/// `attack_requirements` and `attacks_despite_defender` of an Aura or Equipment, true of exactly the permanent the source is attached to. It is no
/// ability of that permanent, so the permanent
/// losing all its abilities leaves the rule in force (CR 613.1f). Infinite Coursework's and Enchanted River's Grasp's
/// "doesn't untap" (CR 502.3), Frozen in Ice's "can't become untapped" and Unable to Scream's "can't be turned face up"
/// (CR 708.7), Animate Wall's "enchanted Wall can attack as though it didn't have defender" (CR 702.3b), Airtight Alibi's
/// "can't become suspected" (CR 701.60) and Mogis's Warhound's "attacks each combat if able" (CR 508.1d), print it.
pub fn attached_to_it(q: &dyn Query, asker: &Asker, affected: ObjectId) -> bool {
    q.obj(asker.source).attached_to == Some(affected)
}

/// "... must be blocked if able" (CR 509.1c) as a `CardDef::must_be_blocked` entry, for an Equipment or Aura: the requirement is on
/// the creature it is attached to, and only while that creature attacks. An Equipment's or Aura's own rule, not an ability the
/// creature gains (it has no "has"), so the creature losing its abilities leaves it in force (CR 613.1f). The Masamune and
/// Predatory Impetus print it.
pub fn attached_attacker_must_be_blocked_if_able(q: &dyn Query, source: ObjectId, attacker: ObjectId) -> bool {
    q.obj(source).attached_to == Some(attacker) && q.is_attacking(attacker)
}

/// "When this Aura enters, suspect enchanted creature" (CR 701.60a, 303.4): the creature the Aura is attached to as the
/// trigger resolves, or, if the Aura has left the battlefield by then, the one it was attached to as it left (CR 608.2h).
/// A creature that has left the battlefield is a new object nothing reaches (CR 400.7). Convenient Target and Incriminating
/// Impetus print it.
pub fn suspect_enchanted_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(enchanted) = g.obj(item.object).attached_to {
        g.suspect(enchanted);
    }
    Ok(())
}

/// "Enchanted by an Aura you control" (CR 303.4b): an Aura that `you` control is attached to `creature`, whoever controls the
/// creature. Eriette of the Charmed Apple, Kaima, the Fractured Calm and Killian, Decisive Mentor print it.
pub fn enchanted_by_an_aura_you_control(q: &dyn Query, you: PlayerId, creature: ObjectId) -> bool {
    q.state().battlefield().iter().any(|&a| q.attached_to(a) == Some(creature) && q.controller(a) == you && q.chars(a).has_subtype(Subtype::Aura))
}

/// "Enchanted permanent's activated abilities can't be activated" (CR 602.5, 605.1a) as a `CardDef::activation_rules` entry: every
/// activated ability of the permanent this Aura is attached to - mana abilities too - whoever would activate it. The Aura's rule, not an
/// ability of the permanent (CR 113.1a), so the permanent losing its abilities leaves it in force (CR 613.1f). Stuck in Summoner's
/// Sanctum and Petrify print it.
pub fn enchanted_permanent_cant_activate(q: &dyn Query, asker: &Asker, _: PlayerId, source: ObjectId, _: &ActivatedDef) -> bool {
    !attached_to_it(q, asker, source)
}

/// "For as long as [this Equipment / that Aura] remains attached to it" (CR 611.2b) as a `Lasting` condition: the attachment is
/// the object recorded as the effect's source (the handle the duration follows), still the same object on the battlefield and attached to the permanent the effect affects; one that has
/// moved to another permanent, become unattached, or left (a new object, CR 400.7) ends it for good. Assimilation Aegis (its own
/// Equipment) and Eriette the Beguiler (the Aura that set off its trigger) print it.
pub fn source_remains_attached_to_it(q: &dyn Query, e: &ContinuousEffect) -> bool {
    q.attached_to(e.source) == Some(e.affected)
}

/// "Activate only if enchanted land is untapped" (CR 602.5): a restriction on activating an Aura's ability, true while the
/// permanent the source is attached to is untapped, and false while the source is attached to nothing. Earthlore and
/// Tourach's Gate print it.
pub fn enchanted_permanent_untapped(q: &dyn Query, asker: &Asker) -> bool {
    q.attached_to(asker.source).is_some_and(|id| !q.obj(id).tapped)
}

/// "Tap enchanted creature" / "tap equipped creature" (CR 701.26a, 303.4m): the permanent the source is attached to when
/// the ability resolves. The creature, if there is one, for what the rest of the text does to it. Frozen in Ice and
/// Infinite Coursework print it.
pub fn tap_attached(g: &mut dyn Game, item: &StackItem) -> Option<ObjectId> {
    let creature = g.obj(item.object).attached_to?;
    g.tap(creature);
    Some(creature)
}

/// "At the beginning of the upkeep of enchanted creature's controller, put a [kind] counter on that creature" (CR 122.6), for
/// `ENCHANTED_PERMANENTS_CONTROLLERS_UPKEEP_HOST`: the creature the Aura enchanted as the upkeep began, the trigger's subject,
/// wherever the Aura has gone since; one that has left the battlefield gets nothing (CR 400.7). Essence Flare and Takklemaggot
/// put a -0/-1 counter, Unstable Mutation a -1/-1 counter. Armory of Iroas puts a
/// +1/+1 counter on the creature that attacked, the subject of `ATTACHED_CREATURE_ATTACKS_SUBJECT`.
pub fn put_counter_on_that_creature(g: &mut dyn Game, item: &StackItem, kind: CounterKind) -> Result<(), Suspend> {
    if let Some(creature) = item.subject.object() {
        g.add_counters(creature, kind, 1);
    }
    Ok(())
}

/// "Return this card to the battlefield attached to that creature" (CR 303.4i), as the delayed ability set up about the Aura's
/// card (`StackItem::subject`) and the creature that came onto the battlefield (its event objects): under the ability's
/// controller, and only while the creature is still that object and could be enchanted by it; otherwise the card stays where it
/// is (CR 400.7; Gift of Immortality's ruling, 2013-09-15). An Aura can't enchant two objects, so with several creatures (the
/// cards of a merged permanent) its controller chooses which (CR 303.4d). Gift of Immortality and Next of Kin print it.
pub fn return_this_card_attached_to_those_creatures(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = item.subject.object() else { return Ok(()) };
    let mut creatures = g.event_objects(item).to_vec();
    creatures.retain(|&creature| g.could_enter_attached(card, item.controller, creature));
    let chosen = choose::select(g, item.controller, item.object, Purpose::Attach, creatures, select::cards(select::exactly(1)))?;
    if let Some(&creature) = chosen.first() {
        g.put_onto_battlefield_attached(card, item.controller, creature)?;
    }
    Ok(())
}

/// "Shuffle enchanted creature/permanent into its owner's library" as an effect of the Aura (CR 701.24, 303.4m, 608.2h): the permanent
/// the Aura is attached to as the ability resolves goes into its owner's library, which is shuffled even if the permanent can't get
/// there (CR 701.24c). If the Aura has left the battlefield by then, it is the permanent it was attached to as it left (CR 608.2h):
/// nothing if that permanent had left first and the Aura was put away unattached (CR 704.5m), and then no library is shuffled, since no
/// owner is named (as in the 2007-02-01 ruling on Followed Footsteps' "enchanted creature").
/// Stay Hidden, Stay Silent and Dramatic Accusation print it.
pub fn shuffle_enchanted_into_library(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(permanent) = g.last_attached_to(item.object) {
        g.put_into_library(&[permanent], LibraryPlace::ShuffledIn);
    }
    Ok(())
}

/// "Tap enchanted creature/permanent" as a triggered or activated ability's effect: taps the permanent the Aura is attached to as
/// the ability resolves (CR 303.4m, 701.26a, 608.2h). Frozen in Ice, Paralyze, Sleep Magic, Tractor Beam and others print it as a
/// trigger, Freed from the Real as an activated ability.
pub fn tap_enchanted(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tap_attached(g, item);
    Ok(())
}

/// "Untap enchanted creature/permanent" (CR 701.26b, 303.4m): the permanent the source is attached to when the ability
/// resolves, or, if the Aura has left the battlefield by then, the one it was attached to as it left (CR 608.2h, 113.7a: the
/// ability exists independently of its source and uses the source's last known information). That is the object's own
/// `attached_to`, read raw: `Query::attached_to` answers None once the Aura is gone. The creature, if there is one, for what
/// the rest of the text does to it. Airtight Alibi and Paralyze print it.
pub fn untap_attached(g: &mut dyn Game, item: &StackItem) -> Option<ObjectId> {
    let creature = g.obj(item.object).attached_to?;
    g.untap(creature);
    Some(creature)
}

/// "Untap enchanted creature/permanent" as a triggered or activated ability's effect, read as `untap_attached` does. Instill
/// Energy, Silken Strength and Freed from the Real print it.
pub fn untap_enchanted(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    untap_attached(g, item);
    Ok(())
}

/// "It loses "enchant creature card in a graveyard" and gains "enchant creature put onto the battlefield with this Aura."
/// Return enchanted creature card to the battlefield under your control and attach this Aura to it" - "put ... onto the
/// battlefield tapped" when `TAPPED` (CR 110.5b). The enchant abilities change in layer 6 (CR 613.1f) for as long as the
/// Aura is this object; the card enters under the ability's controller with the Aura attached to it, the creature put onto
/// the battlefield with it (`Game::put_onto_battlefield_with_aura`). A card that can't enter leaves the Aura on a card it may
/// no longer enchant, and the state-based actions put it into its owner's graveyard (CR 303.4c, 704.5m). Animate Dead returns
/// the card untapped, Dance of the Dead puts it onto the battlefield tapped.
pub fn put_enchanted_creature_card_onto_the_battlefield<const TAPPED: bool>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    instruction(g, |g| {
        g.add_effect(item.object, item.object, EffectKind::LoseEnchant(item.ability.card), Duration::Indefinite);
        g.add_effect(item.object, item.object, EffectKind::Enchant(item.ability.card), Duration::Indefinite);
    });
    let Some(card) = g.obj(item.object).attached_to else { return Ok(()) };
    g.put_onto_battlefield_with_aura(card, item.controller, item.object, TAPPED)?;
    Ok(())
}

/// "When this Aura leaves the battlefield, that creature's controller sacrifices it" (CR 701.21a): the creature put onto the
/// battlefield with this Aura (`Game::put_onto_battlefield_with_aura`), if it is still that object (CR 400.7), sacrificed by
/// whoever controls it as the ability resolves. Animate Dead, Necromancy and Dance of the Dead print it.
pub fn sacrifice_creature_put_onto_the_battlefield_with_this(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let entered: Vec<ObjectId> =
        g.state().battlefield().iter().copied().filter(|&id| g.obj(id).entered_with == Some(item.object)).collect();
    let each: Vec<(PlayerId, ObjectId)> = entered.into_iter().map(|id| (g.controller(id), id)).collect();
    g.sacrifice_each(&each);
    Ok(())
}

const PAY_TO_UNTAP: Question = Question::new(
    "Pay", "pay {cost} to untap the enchanted creature?", "", "Pay {cost}", "Don't pay",
);

/// "At the beginning of the upkeep of enchanted creature's controller, that player may pay [mana]. If the player does, untap
/// that creature" (CR 118.12, 701.26b), for `ENCHANTED_PERMANENTS_CONTROLLERS_UPKEEP_HOST`: the upkeep player may pay even if
/// control or attachment has since changed. The Aura's current attachment, or its last attachment if it left, identifies the
/// creature to untap (CR 303.4m, 608.2h). Paralyze ({4}) and Dance of the Dead ({1}{B}) print it.
pub fn upkeep_player_may_pay_to_untap_enchanted(g: &mut dyn Game, item: &StackItem, mana: Cost) -> Result<(), Suspend> {
    let player = PlayerId(item.data[0] as u8);
    if g.state().in_game(player) && g.may_pay(g.item_asker(item, player), item.object, mana, &PAY_TO_UNTAP)? {
        g.end_sentence();
        untap_attached(g, item);
    }
    Ok(())
}

/// Living weapon (CR 702.92a): create a 0/0 black Phyrexian Germ creature token, then attach this Equipment to it.
/// The Equipment attaches only if it is still on the battlefield and the token was made (CR 701.3b).
/// `LIVING_WEAPON` is the ability.
fn living_weapon(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let germ = g.card_id(&crate::tokens::GERM);
    // The Germ is the keyword's (CR 702.92a), whatever the card's text says now.
    let made = g.create_tokens_worded(&[(germ, item.controller)], false, None, Words::NONE)?;
    attach_this_to_the_token(g, item, &made)
}

/// The token "it" is in "create [a creature token], then attach `equipment` to it", of the tokens `made`. When a replacement
/// effect made more than one creature token of it, the ability's controller chooses which (Field-Tested Frying Pan's 2023-06-16
/// ruling): two alike under Doubling Season, or Chatterfang's Squirrel, to which all the effect says of the token applies too
/// (its 2021-06-18 ruling). None when the Equipment has left the battlefield or no creature token is there (CR 701.3b, 301.5c).
/// Cori-Steel Cutter may attach to it, Grip of Phyresis attaches the Equipment it targets, and Ajani's Chosen may attach an Aura; an Equipment that attaches itself
/// without a choice calls `attach_this_to_the_token`.
pub fn the_token_to_equip(g: &mut dyn Game, item: &StackItem, equipment: ObjectId, made: &[ObjectId]) -> Result<Option<ObjectId>, Suspend> {
    if !targets::permanent(g, equipment) {
        return Ok(None);
    }
    let tokens: Vec<ObjectId> = made.iter().copied().filter(|&token| targets::permanent(g, token) && g.chars(token).is(CardType::Creature)).collect();
    if tokens.len() < 2 {
        return Ok(tokens.first().copied());
    }
    Ok(choose::select(g, item.controller, item.object, Purpose::Attach, tokens, select::creature_permanents(select::exactly(1)))?.first().copied())
}

/// "... then attach this Equipment to it" (CR 701.3a), of the tokens `made`: `the_token_to_equip`, and the Equipment attached to
/// it. Living weapon, job select, For Mirrodin! and Auxiliary Boosters do it.
pub fn attach_this_to_the_token(g: &mut dyn Game, item: &StackItem, made: &[ObjectId]) -> Result<(), Suspend> {
    if let Some(token) = the_token_to_equip(g, item, item.object, made)? {
        g.attach(item.object, token);
    }
    Ok(())
}

/// Living weapon (CR 702.92a), the whole triggered ability: a card with it lists this among its `abilities` and
/// `tokens::GERM` among its `EXTRA` definitions. Batterskull, Kaldra Compleat, Mortarpod and Nettlecyst print it.
pub const LIVING_WEAPON: AbilityDef = triggered(
    crate::triggers::THIS_ENTERS,
    living_weapon,
    "Living weapon (When this Equipment enters, create a 0/0 black Phyrexian Germ creature token, then attach this to it.)",
);

/// "Create [a token], then attach this Equipment to it" (CR 701.3a, 701.3b, 608.2c): the token is made first, then the Equipment
/// attaches to it if it is still on the battlefield as this resolves and the token is still there (`attach_this_to_the_token`).
/// Dwarven Shortsword (a 2/2 red Dwarf) and Kyoshi Battle Fan (a 1/1 white Ally) print it.
pub fn create_a_token_then_attach_this(g: &mut dyn Game, item: &StackItem, token: &'static CardDef) -> Result<(), Suspend> {
    let made = crate::tokens::create(g, item.controller, token, 1)?;
    g.end_sentence();
    attach_this_to_the_token(g, item, &made)
}

const PAY_TO_CREATE_A_TOKEN: Question = Question::new("CreateToken", "pay {cost} to create a token and attach this to it?", "", "Pay {cost}", "Don't pay");

/// "You may pay {cost}. If you do, create [a token], then attach this to it" (Draugr's Helm, Dwarven Hammer, Elven Bow, Giant's
/// Amulet): the controller is asked once whether to pay; only a payment makes the token, and then the Equipment attaches to it
/// by `create_a_token_then_attach_this`.
pub fn pay_then_create_a_token_then_attach_this(g: &mut dyn Game, item: &StackItem, payment: ManaCost, token: &'static CardDef) -> Result<(), Suspend> {
    if g.may_pay(g.item_asker(item, item.controller), item.object, Cost::mana(payment), &PAY_TO_CREATE_A_TOKEN)? {
        create_a_token_then_attach_this(g, item, token)?;
    }
    Ok(())
}
