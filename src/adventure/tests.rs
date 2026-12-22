use super::*;

#[test]
fn pre_masterwork_saves_keep_their_stock_and_in_progress_sites() {
    let level = Level::at(6);
    let mut island = Island::new(level);
    island.add(Good::Wood, 11);
    assert!(island.plan_build(level, 0, Build::Sawmill));
    let mut snapshot = serde_json::to_value(&island).unwrap();
    snapshot["stores"].as_array_mut().unwrap().truncate(19);
    for field in ["needed", "materials"] {
        snapshot["construction"][0][field]
            .as_array_mut()
            .unwrap()
            .truncate(19);
    }
    for field in [
        "masterwork_lots",
        "base_crafted",
        "overflow",
        "dropped",
        "encounters",
        "market",
    ] {
        snapshot.as_object_mut().unwrap().remove(field);
    }
    let restored: Island = serde_json::from_value(snapshot).unwrap();
    assert_eq!(restored.amount(Good::Wood), 11);
    assert_eq!(restored.amount(Good::Masterwork), 0);
    assert_eq!(
        restored.site(0).unwrap().needed,
        island.site(0).unwrap().needed
    );
    assert_eq!(restored.base_crafted, 0);
    assert_eq!(restored.overflow_total(), 0);
    assert!(restored.dropped.is_empty());
    assert!(!restored.market.blueprint);
}

#[test]
fn island_encounters_appear_through_play_and_use_walkable_locations() {
    let kinds = [
        Event::Arrival,
        Event::Fire,
        Event::Ruin,
        Event::Fever,
        Event::Festival,
        Event::Relic,
        Event::Stray,
    ];
    for region in Region::ALL {
        let mut seen = [false; 7];
        for stage in 1..CORE_HARBORS {
            let level = Level::at(region as usize * CORE_HARBORS + stage);
            let map = Terrain::new(level);
            let mut island = Island::new(level);
            assert!(island.update_encounters(level, 12.0).offered.is_empty());
            // Later visitors only come once the island has reached its goals.
            for goal in level.goals() {
                for _ in island.progress(goal)..goal.count {
                    let free = (0..island.lots.len())
                        .find(|&lot| island.lots[lot].is_none() && goal.kind.fits(level, lot))
                        .unwrap();
                    island.lots[free] = Some(Property {
                        kind: goal.kind,
                        tier: goal.tier,
                    });
                }
            }
            let events = island.update_encounters(level, 200.0);
            assert_eq!(events.offered.len(), level.encounter_count());
            let mut on_island = [false; 7];
            for id in events.offered {
                let spec = level.encounter(id).unwrap();
                let kind = kinds.iter().position(|&kind| kind == spec.event).unwrap();
                assert!(!on_island[kind]);
                on_island[kind] = true;
                seen[kind] = true;
                let at = map.events[id];
                assert!(
                    map.walkable(at, &island.lots)
                        && map.plots.iter().all(|p| p.distance(at) > 3.3),
                    "{} · {}",
                    level.name,
                    spec.title
                );
                assert!(
                    map.route(terrain::HALL_DOOR, at, 1.1, &island.lots)
                        .is_some(),
                    "{} · {}",
                    level.name,
                    spec.title
                );
                let source = match spec.event {
                    Event::Fire => map.shore_intake,
                    Event::Relic => map.finds[id],
                    _ => terrain::HALL_DOOR,
                };
                assert!(
                    map.route(at, source, 1.3, &island.lots).is_some(),
                    "{} · {}",
                    level.name,
                    spec.title
                );
                island.encounters.changed(id, EncounterStatus::Seeking);
                if let Some((good, count)) = spec.cargo
                    && island.amount(good) < count
                {
                    assert!(!island.encounter_pickup(level, id));
                    island.add(good, count - island.amount(good));
                }
                assert!(island.encounter_pickup(level, id));
                let walks = spec.event == Event::Stray;
                assert_eq!(island.has_cargo(), !walks);
                assert!(walks || !island.pack_order(level));
                island.encounters.changed(id, EncounterStatus::Working);
                let before = island.amount(spec.reward.0);
                assert_eq!(island.update_encounters(level, 10.1).finished, [id]);
                assert_eq!(island.amount(spec.reward.0), before + spec.reward.1);
                assert!(island.update_encounters(level, 12.0).finished.is_empty());
            }
        }
        assert!(seen.into_iter().all(|appeared| appeared));
    }
}

#[test]
fn a_fire_can_be_put_out_using_a_well_or_the_shore() {
    let mut adventure = Adventure::default();
    adventure.open(2, true);
    adventure.screen = Screen::Walk;
    let mut game = Game::default();
    let mut save = Campaign::default();
    let map = adventure.terrain.clone().unwrap();
    assert_eq!(map.level.encounter(0).unwrap().event, Event::Fire);
    let site = Target::Encounter(0);
    let water = Target::EncounterSource(0);
    let island = adventure.active_mut().unwrap();
    island.encounters.changed(0, EncounterStatus::Offered);
    island.position = map.events[0].to_array();
    act(Command::Use(site), &mut adventure, &mut game, &mut save);
    assert_eq!(adventure.encounter_target(0), Some(water));
    assert_eq!(adventure.target_position(water), Some(map.shore_intake));
    let island = adventure.active_mut().unwrap();
    island.lots[0] = Some(Property {
        kind: Build::Harbor(map.level.well()),
        tier: 1,
    });
    assert_eq!(adventure.target_position(water), Some(map.plots[0]));
    adventure.active_mut().unwrap().lots[0] = None;
    adventure.active_mut().unwrap().position = map.shore_intake.to_array();
    act(Command::Use(water), &mut adventure, &mut game, &mut save);
    assert_eq!(adventure.waypoint, Some(site));
    adventure.active_mut().unwrap().position = map.events[0].to_array();
    act(Command::Use(site), &mut adventure, &mut game, &mut save);
    assert_eq!(
        adventure.active().unwrap().encounters.visits[0].status,
        EncounterStatus::Working
    );
    assert_eq!(
        adventure
            .active_mut()
            .unwrap()
            .update_encounters(map.level, 3.0)
            .finished,
        [0]
    );
    assert!(adventure.target_position(site).is_none());
}

#[test]
fn showing_a_waypoint_leaves_nili_in_place_and_finds_a_walkable_detour() {
    let mut adventure = Adventure::default();
    adventure.open(0, true);
    let mut game = Game::default();
    let mut save = Campaign::default();
    let start = Vec2::new(-5.0, -0.3);
    adventure.active_mut().unwrap().position = start.to_array();
    let target = Target::Deposit(1);

    act(
        Command::SetRoute(target),
        &mut adventure,
        &mut game,
        &mut save,
    );
    assert_eq!(adventure.screen, Screen::Walk);
    assert_eq!(adventure.active().unwrap().position, start.to_array());
    let path = adventure.waypoint_path().unwrap();
    assert_eq!(path[0], start);
    assert!(path.len() > 2, "the direct path crosses the town hall");
    let destination = adventure.target_position(target).unwrap();
    assert!(path.last().unwrap().distance(destination) < reach(target));
    let terrain = adventure.terrain.as_ref().unwrap();
    let lots = &adventure.active().unwrap().lots;
    for edge in path.windows(2) {
        assert!(
            terrain
                .walk(edge[0], edge[1] - edge[0], lots)
                .distance(edge[1])
                < 0.001
        );
    }

    act(Command::ClearRoute, &mut adventure, &mut game, &mut save);
    assert!(adventure.waypoint_path().is_none());
}

#[test]
fn a_completed_island_can_be_played_on_and_its_summary_reopened() {
    let mut adventure = Adventure {
        book: Book::default(),
        ..Adventure::default()
    };
    adventure.open(0, false);
    adventure.active_mut().unwrap().completed = true;
    let mut game = Game::default();
    let mut save = Campaign::default();
    save.reward_adventure(0);
    let stars = save.available_stars();

    act(Command::Summary, &mut adventure, &mut game, &mut save);
    assert_eq!(adventure.screen, Screen::Finish);
    assert_eq!(first(&adventure), Some(Action::Adventure(Command::Next)));
    act(Command::Close, &mut adventure, &mut game, &mut save);
    assert_eq!(adventure.screen, Screen::Walk);
    assert_eq!(adventure.active().unwrap().index, 0);
    assert!(adventure.unlocked(1));
    adventure.active_mut().unwrap().position = [5.0, 2.1];
    act(Command::Summary, &mut adventure, &mut game, &mut save);
    assert_eq!(adventure.active().unwrap().position, [5.0, 2.1]);
    assert_eq!(adventure.next_island().unwrap().index, 1);
    assert_eq!(save.available_stars(), stars);

    adventure.open(LEVELS - 1, false);
    adventure.active_mut().unwrap().completed = true;
    act(Command::Summary, &mut adventure, &mut game, &mut save);
    assert_eq!(first(&adventure), Some(Action::Adventure(Command::Close)));
}

struct Expedition {
    terrain: Terrain,
    island: Island,
    visits: usize,
    rounds: usize,
}

impl Expedition {
    fn start(index: usize) -> Self {
        let level = Level::at(index);
        Self {
            terrain: Terrain::new(level),
            island: Island::new(level),
            visits: 0,
            rounds: 0,
        }
    }

    fn walk_to(&mut self, position: Vec2, distance: f32) {
        let here = Vec2::from_array(self.island.position);
        if here.distance(position) < distance {
            return;
        }
        let route = self
            .terrain
            .route(here, position, distance - 0.05, &self.island.lots)
            .unwrap_or_else(|| {
                panic!(
                    "{}: keine Route von {here:?} nach {position:?}",
                    self.terrain.level.name
                )
            });
        self.island.position = route.first().copied().unwrap_or(here).to_array();
        self.visits += 1;
    }

    fn swim_to(&mut self, position: Vec2) {
        let here = Vec2::from_array(self.island.position);
        let way = self
            .terrain
            .voyage(here, position, 0.75, &self.island.lots)
            .unwrap_or_else(|| panic!("{}: {here:?} → {position:?}", self.terrain.level.name));
        self.island.position = way.first().copied().unwrap_or(here).to_array();
        self.visits += 1;
    }

    fn supply(&mut self, good: Good, target: u16) {
        if self.island.amount(good) >= target {
            return;
        }
        if Good::RAW.contains(&good) {
            while self.island.amount(good) < target {
                let index = self
                    .island
                    .available_near(&self.terrain, good, terrain::HALL_DOOR)
                    .unwrap_or_else(|| {
                        panic!(
                            "{}: Inselvorrat an {good:?} erschöpft",
                            self.terrain.level.name
                        )
                    });
                self.haul(index, false);
            }
            return;
        }
        let level = self.terrain.level;
        if good == Good::Masterwork {
            self.supply_masterwork(target);
            return;
        }
        if good == Good::Imports {
            while self.island.amount(good) < target {
                self.ensure_trade_marks(IMPORT_PRICE);
                self.walk_to(self.terrain.trade_pier, reach(Target::TradeHarbor));
                assert!(self.island.buy_imports(level));
                self.walk_to(terrain::HALL_DOOR, 1.15);
                assert_eq!(self.island.unload().unwrap().units, IMPORT_UNITS);
            }
            return;
        }
        let output = |build: Build| {
            build
                .recipe(1, level.region)
                .is_some_and(|recipe| recipe.output.0 == good)
        };
        let workshop = self
            .island
            .lots
            .iter()
            .position(|lot| lot.is_some_and(|property| output(property.kind)));
        let lot = workshop.unwrap_or_else(|| {
            let plan = Build::all(level)
                .into_iter()
                .filter(|&plan| output(plan) && !self.island.locked(level, plan, 1))
                .min_by_key(|plan| plan.cost(1).iter().map(|(_, amount)| amount).sum::<u16>())
                .unwrap_or_else(|| {
                    panic!("{}: keine verfügbare Produktion für {good:?}", level.name)
                });
            self.build(plan, None)
        });
        let task = Task::Produce(lot);
        let property = self.island.lots[lot].unwrap();
        let recipe = property.kind.recipe(property.tier, level.region).unwrap();
        let had_masterwork = self.island.set_masterwork(level, lot, false);
        assert!(
            recipe.need.iter().all(|&(input, _)| input != good),
            "{}: Produktionskreislauf für {good:?}",
            level.name
        );
        while self.island.amount(good) < target {
            for _ in 0..4 {
                if self.island.ready(&recipe.need) {
                    break;
                }
                for &(input, amount) in recipe.need.iter().rev() {
                    self.supply(input, amount);
                }
            }
            let assigned = self.island.assign(task, &self.terrain);
            if !assigned {
                self.walk_to(self.terrain.plots[lot], reach(Target::Plot(lot)));
            }
            assert!(
                self.island.start_production(&self.terrain, lot),
                "{}: Betrieb {property:?} steht still",
                level.name
            );
            let batch = self.island.batch(lot).unwrap();
            self.island
                .tick_production(&self.terrain, batch.duration + 0.01);
            assert!(
                self.island.batch(lot).is_none(),
                "{}: Lager voll für {good:?}",
                level.name
            );
            if assigned {
                assert!(self.island.unassign(task));
            }
            self.rounds += 1;
        }
        assert!(
            self.island.amount(good) >= target,
            "{}: zu wenig {good:?}",
            level.name
        );
        if had_masterwork {
            assert!(self.island.set_masterwork(level, lot, true));
        }
    }

    /// Carries one load from node `index` to the hall. Makes room first by sorting out
    /// other goods; `spare_none` also sorts out the node's own good when nothing else is left.
    fn haul(&mut self, index: usize, spare_none: bool) {
        let good = self.terrain.deposits[index].kind;
        while self.island.free_storage() < self.island.capacity() {
            let surplus = Good::ALL
                .into_iter()
                .filter(|&kind| {
                    kind.uses_storage()
                        && (kind != good || spare_none)
                        && self.island.amount(kind) > 0
                })
                .max_by_key(|&kind| (kind != good, self.island.amount(kind)))
                .unwrap_or_else(|| panic!("{}: Kein Platz für {good:?}", self.terrain.level.name));
            assert!(self.island.discard_stock(surplus) > 0);
        }
        let deposit = self.terrain.deposits[index];
        self.walk_to(deposit.at, reach(Target::Deposit(index)));
        let before = self.island.amount(good);
        assert!(self.island.carry_resource(&self.terrain, index).is_some());
        assert_eq!(self.island.amount(good), before);
        self.walk_to(terrain::HALL_DOOR, 1.15);
        assert!(self.island.unload().is_some());
        assert!(
            self.island.cargo.is_none(),
            "{}: Lager kann die Fracht nicht aufnehmen",
            self.terrain.level.name
        );
    }

    /// Pursues one of the island's richer goals the way a player would.
    fn challenge(&mut self, challenge: Challenge) {
        let level = self.terrain.level;
        match challenge {
            Challenge::Citizens(citizens) => self.house(citizens),
            Challenge::Busy(count) => self.work_together(count),
            Challenge::Chain(goods, units) => {
                for good in goods {
                    while self.island.tally.made[good as usize] < units {
                        let more = units - self.island.tally.made[good as usize];
                        self.supply(good, self.island.amount(good) + more);
                    }
                }
            }
            Challenge::Visitors(count) => self.help_visitors(None, count),
            Challenge::Event(event) => self.help_visitors(Some(event), 0),
            Challenge::Crossings(count) => {
                while self.island.market.crossings < count {
                    self.sail();
                }
            }
            Challenge::Vein(units) => {
                let vein = self
                    .terrain
                    .deposits
                    .iter()
                    .position(|deposit| deposit.rich())
                    .unwrap_or_else(|| panic!("{}: keine Erzader", level.name));
                while self.island.tally.vein < units {
                    assert!(self.island.remaining(&self.terrain, vein) > 0);
                    self.haul(vein, true);
                }
            }
            Challenge::Harvest(good, units) => {
                while self.island.tally.gathered[good as usize] < units {
                    let index = self
                        .island
                        .available_near(&self.terrain, good, terrain::HALL_DOOR)
                        .unwrap_or_else(|| panic!("{}: kein {good:?} mehr", level.name));
                    self.haul(index, true);
                }
            }
            Challenge::Pearls(count) => {
                for id in 0..usize::from(count) {
                    let reef = self.terrain.reefs[id];
                    self.swim_to(reef);
                    let mut dive = Dive::new(id, id as u32 * 31);
                    let end = loop {
                        match dive.step(0.1) {
                            Dip::Found(Catch::Pearl) => dive.surface(),
                            Dip::Under | Dip::Found(_) => {}
                            end => break end,
                        }
                    };
                    assert_eq!(end, Dip::Surfaced);
                    self.island.pearls |= 1 << id;
                }
                self.swim_to(terrain::HALL_DOOR);
            }
            Challenge::Gate => {
                for step in 0..SIGNS {
                    self.walk_to(self.terrain.signs[step], 1.5);
                    self.island.signs |= 1 << step;
                }
                self.swim_to(self.terrain.landing());
                let mut played = Vec::new();
                let known = self.island.known_tune(&self.terrain);
                for symbol in known.into_iter().flatten() {
                    self.swim_to(self.terrain.plate(symbol));
                    self.island.gate = sea::tread(&self.terrain.tune(), &mut played, symbol)
                        .inspect(|&open| assert!(open))
                        .is_some();
                }
                self.swim_to(terrain::HALL_DOOR);
            }
        }
        assert!(
            self.island.reached(level, Objective::Challenge(challenge)),
            "{}: {challenge:?}",
            level.name
        );
    }

    /// More citizens: first one upgrade per home, then new homes, then more upgrades.
    fn house(&mut self, citizens: u16) {
        let level = self.terrain.level;
        let home = Build::Harbor(level.home());
        while self.island.staff() < citizens {
            let smallest = self.island.smallest_home(level);
            let vacant = (0..self.island.lots.len()).any(|lot| self.island.lots[lot].is_none());
            match smallest {
                Some(lot) if self.island.lots[lot].unwrap().tier < 2 || !vacant => {
                    self.build(home, Some(lot))
                }
                _ => self.build(home, None),
            };
        }
    }

    /// Gives `count` different workshops a citizen and their goods, then starts them
    /// all before any of them finishes.
    fn work_together(&mut self, count: u8) {
        let level = self.terrain.level;
        let region = level.region;
        let crafts = |kind: Build, tier: u8| {
            kind.recipe(tier, region)
                .is_some_and(|recipe| !recipe.need.is_empty() && !recipe.output.0.uses_storage())
        };
        let count = usize::from(count);
        let mut lots = Vec::new();
        loop {
            lots.clear();
            let mut kinds = Vec::new();
            for lot in 0..self.island.lots.len() {
                if let Some(property) = self.island.lots[lot]
                    && crafts(property.kind, property.tier)
                    && !self.island.makes_masterwork(lot)
                    && !kinds.contains(&property.kind)
                {
                    kinds.push(property.kind);
                    lots.push(lot);
                }
            }
            if lots.len() >= count {
                break;
            }
            let plan = Build::all(level)
                .into_iter()
                .filter(|&plan| {
                    crafts(plan, 1) && !kinds.contains(&plan) && !self.island.locked(level, plan, 1)
                })
                .min_by_key(|plan| plan.cost(1).iter().map(|(_, units)| units).sum::<u16>())
                .unwrap_or_else(|| panic!("{}: keine weitere Werkstatt", level.name));
            self.build(plan, None);
        }
        lots.truncate(count);
        let mut need: Vec<(Good, u16)> = Vec::new();
        for &lot in &lots {
            for (good, units) in self.island.recipe_for(level, lot).unwrap().need {
                match need.iter_mut().find(|(kind, _)| *kind == good) {
                    Some(entry) => entry.1 += units,
                    None => need.push((good, units)),
                }
            }
        }
        for _ in 0..6 {
            if self.island.ready(&need) {
                break;
            }
            for &(good, units) in need.iter().rev() {
                self.supply(good, units);
            }
        }
        assert!(self.island.ready(&need), "{}: {need:?}", level.name);
        for &lot in &lots {
            assert!(self.island.assign(Task::Produce(lot), &self.terrain));
            assert!(self.island.start_production(&self.terrain, lot));
        }
        assert!(
            usize::from(self.island.tally.busy) >= count,
            "{}",
            level.name
        );
        let longest = lots
            .iter()
            .map(|&lot| self.island.batch(lot).unwrap().duration)
            .fold(0.0, f32::max);
        self.island.tick_production(&self.terrain, longest + 0.01);
        for &lot in &lots {
            assert!(self.island.batch(lot).is_none());
            assert!(self.island.unassign(Task::Produce(lot)));
        }
        self.rounds += lots.len();
    }

    /// Helps visitors until `count` were helped or, with `wanted`, until that event was
    /// solved. Others who come first get help too, so new rounds can bring the event.
    fn help_visitors(&mut self, wanted: Option<Event>, count: u8) {
        let level = self.terrain.level;
        let mut waited = 0.0;
        while match wanted {
            Some(event) => !self.island.tally.solved(event),
            None => self.island.tally.helped < count,
        } {
            let offered: Vec<usize> = (0..level.encounter_count())
                .filter(|&slot| {
                    self.island.encounters.visits[slot].status == EncounterStatus::Offered
                })
                .collect();
            let pick = offered
                .iter()
                .copied()
                .find(|&slot| {
                    wanted.is_none_or(|event| {
                        self.island.encounter(level, slot).unwrap().event == event
                    })
                })
                .or_else(|| offered.first().copied());
            if let Some(slot) = pick {
                self.help(slot);
            } else {
                self.island.update_encounters(level, 2.0);
                waited += 2.0;
                assert!(waited < 3600.0, "{}: kein Besuch {wanted:?}", level.name);
            }
        }
    }

    fn help(&mut self, slot: usize) {
        let level = self.terrain.level;
        let spec = self.island.encounter(level, slot).unwrap();
        let place = self.terrain.events[slot];
        self.walk_to(place, reach(Target::Encounter(slot)));
        self.island
            .encounters
            .changed(slot, EncounterStatus::Seeking);
        if let Some((good, count)) = spec.cargo {
            self.supply(good, count);
        }
        let source = match spec.event {
            Event::Fire => (0..self.island.lots.len())
                .filter(|&lot| {
                    matches!(self.island.lots[lot], Some(Property { kind: Build::Harbor(kind), .. }) if kind.water_source())
                })
                .map(|lot| self.terrain.plots[lot])
                .min_by(|a, b| a.distance(place).total_cmp(&b.distance(place)))
                .unwrap_or(self.terrain.shore_intake),
            Event::Relic => self.terrain.finds[slot],
            _ => terrain::HALL_DOOR + Vec2::new(-0.53, 0.26),
        };
        self.walk_to(source, reach(Target::EncounterSource(slot)));
        assert!(
            self.island.encounter_pickup(level, slot),
            "{}: {}",
            level.name,
            spec.title
        );
        self.walk_to(place, reach(Target::Encounter(slot)));
        self.island
            .encounters
            .changed(slot, EncounterStatus::Working);
        let helped = self.island.tally.helped;
        for _ in 0..40 {
            if self.island.encounters.visits[slot].status == EncounterStatus::Finished {
                break;
            }
            self.island.update_encounters(level, 0.5);
        }
        assert_eq!(self.island.tally.helped, helped + 1, "{}", spec.title);
        assert!(self.island.tally.solved(spec.event));
        self.visits += 1;
    }

    /// Ships one regular trade load to the neighbour harbour and waits for the return.
    fn sail(&mut self) {
        let level = self.terrain.level;
        let offer = level.export(Export::Regular).unwrap();
        let crossings = self.island.market.crossings;
        self.supply(offer.good, offer.units);
        self.walk_to(terrain::HALL_DOOR, 1.15);
        assert!(self.island.pack_export(level, Export::Regular));
        self.walk_to(self.terrain.trade_pier, reach(Target::TradeHarbor));
        assert!(self.island.launch_export(level));
        assert!(
            self.island
                .tick_export(level, offer.seconds * 0.5)
                .is_none()
        );
        assert_eq!(
            self.island.tick_export(level, offer.seconds * 0.5 + 0.01),
            Some(offer.marks)
        );
        assert_eq!(self.island.market.crossings, crossings + 1);
    }

    fn supply_masterwork(&mut self, target: u16) {
        let level = self.terrain.level;
        let order = level.work_order().unwrap();
        let lot = self
            .island
            .lots
            .iter()
            .position(|property| property.is_some_and(|property| property.kind == order.workshop))
            .unwrap_or_else(|| self.build(order.workshop, None));
        if self.island.base_crafted < order.base_needed {
            assert!(!self.island.set_masterwork(level, lot, true));
            while self.island.base_crafted < order.base_needed {
                self.run_workshop(lot);
            }
        }
        while self.island.lots[lot].unwrap().tier < order.tier {
            assert!(!self.island.set_masterwork(level, lot, true));
            self.build(order.workshop, Some(lot));
        }
        if !self.island.makes_masterwork(lot) {
            assert!(self.island.set_masterwork(level, lot, true));
        }
        while self.island.amount(Good::Masterwork) < target {
            self.run_workshop(lot);
        }
        assert!(self.island.set_masterwork(level, lot, false));
    }

    fn ensure_trade_marks(&mut self, target: u16) {
        while self.island.market.marks < target {
            self.sail();
        }
    }

    fn run_workshop(&mut self, lot: usize) {
        let level = self.terrain.level;
        let recipe = self.island.recipe_for(level, lot).unwrap();
        for (good, quantity) in recipe.need {
            self.supply(good, quantity);
        }
        self.walk_to(self.terrain.plots[lot], reach(Target::Plot(lot)));
        let before = self.island.amount(recipe.output.0);
        assert!(
            self.island.start_production(&self.terrain, lot),
            "{}: {lot} steht still",
            level.name
        );
        let batch = self.island.batch(lot).unwrap();
        self.island
            .tick_production(&self.terrain, batch.duration * 0.5);
        assert_eq!(self.island.amount(recipe.output.0), before);
        self.island
            .tick_production(&self.terrain, batch.duration * 0.5 + 0.01);
        assert!(self.island.amount(recipe.output.0) > before);
        self.rounds += 1;
    }

    fn build(&mut self, kind: Build, previous: Option<usize>) -> usize {
        let level = self.terrain.level;
        let vacant = |town: &Island| {
            town.lots
                .iter()
                .enumerate()
                .find(|(lot, p)| p.is_none() && kind.fits(level, *lot))
                .map(|(lot, _)| lot)
        };
        let lot = previous
            .or_else(|| vacant(&self.island))
            .unwrap_or_else(|| panic!("{}: kein Bauplatz für {kind:?}", level.name));
        let tier = self.island.lots[lot].map_or(1, |p| p.tier + 1);
        assert!(
            !self.island.locked(level, kind, tier),
            "{}: {kind:?} {tier} gesperrt",
            level.name
        );
        let costs = kind.cost(tier);
        for _ in 0..4 {
            if self.island.ready(&costs) {
                break;
            }
            for &(good, count) in costs.iter().rev() {
                self.supply(good, count);
            }
        }
        // Supporting workshops may have occupied that vacant lot in the meantime.
        let lot = if previous.is_none() && self.island.lots[lot].is_some() {
            vacant(&self.island).unwrap()
        } else {
            lot
        };
        let at = self.terrain.plots[lot];
        self.walk_to(at, reach(Target::Plot(lot)));
        assert!(
            self.island.plan_build(level, lot, kind),
            "{}: Bau abgelehnt für {kind:?} Stufe {tier}",
            level.name
        );
        assert!(self.island.with_crew(lot, -1));
        while !self.island.site(lot).unwrap().ready() {
            self.walk_to(terrain::HALL_DOOR, 1.15);
            let load = self.island.take_building_load(lot).unwrap();
            self.walk_to(at, reach(Target::Plot(lot)));
            assert_eq!(self.island.drop_building_load(lot), Some(load));
        }
        let seconds = self.island.site(lot).unwrap().seconds();
        assert_eq!(
            self.island
                .tick_construction(&self.terrain, seconds + 0.03, Some(lot))
                .1,
            [lot]
        );
        assert!(!Terrain::inside_building(
            Vec2::from_array(self.island.position) - at
        ));
        lot
    }

    fn quest(&mut self) {
        let level = self.terrain.level;
        let goal = level.requirements()[2];
        assert!(self.island.locked(level, level.plan().unwrap(), goal.tier));
        assert_eq!(advance_quest(&mut self.island, level, Target::Relic), None);
        self.walk_to(self.terrain.shrine, reach(Target::Shrine));
        assert!(advance_quest(&mut self.island, level, Target::Shrine).is_some());
        if level.expedition() {
            assert_eq!(self.island.quest, Quest::Searching);
            self.walk_to(self.terrain.relic, reach(Target::Relic));
            assert!(advance_quest(&mut self.island, level, Target::Relic).is_some());
            assert_eq!(self.island.quest, Quest::Carrying);
            self.walk_to(self.terrain.shrine, reach(Target::Shrine));
            assert!(advance_quest(&mut self.island, level, Target::Shrine).is_some());
        }
        if let Some((good, count)) = level.offering() {
            assert_eq!(self.island.quest, Quest::Offering);
            assert!(advance_quest(&mut self.island, level, Target::Shrine).is_none());
            self.supply(good, count);
            self.walk_to(self.terrain.shrine, reach(Target::Shrine));
            let before = self.island.amount(good);
            assert!(advance_quest(&mut self.island, level, Target::Shrine).is_some());
            assert_eq!(self.island.amount(good), before - count);
        }
        assert_eq!(self.island.quest, Quest::Finished);
        assert!(!self.island.locked(level, level.plan().unwrap(), goal.tier));
    }

    fn requirements(&mut self, count: usize) {
        let level = self.terrain.level;
        for req in level.requirements()[..count].iter().copied() {
            while self.island.progress(req) < req.count {
                let slot = self
                    .island
                    .lots
                    .iter()
                    .position(|p| p.is_some_and(|p| p.kind == req.kind && p.tier < req.tier));
                self.build(req.kind, slot);
            }
        }
    }
}

#[test]
fn all_sixty_expeditions_have_walkable_goals_and_finish_with_real_production() {
    let mut total_visits = 0;
    let mut total_cycles = 0;
    for index in 0..LEVELS {
        let mut run = Expedition::start(index);
        let level = run.terrain.level;
        assert!(!run.island.victory(level));
        assert!(run.island.lots.iter().all(Option::is_none));
        run.requirements(2);
        if level.stage >= 1 {
            run.build(Build::Harbor(crate::model::Kind::Storehouse), None);
        }
        if level.stage >= 7 {
            run.build(Build::Harbor(crate::model::Kind::Storehouse), None);
        }
        if level.plan().is_some() {
            run.quest();
        }
        run.requirements(3);
        for goal in level.goals() {
            if goal.kind == Build::Monument {
                assert!(run.island.locked(level, goal.kind, 1));
                run.ensure_trade_marks(PLAN_PRICE);
                run.walk_to(run.terrain.trade_pier, reach(Target::TradeHarbor));
                assert!(run.island.buy_monument(level));
            }
            while run.island.progress(goal) < goal.count {
                let slot = run
                    .island
                    .lots
                    .iter()
                    .position(|p| p.is_some_and(|p| p.kind == goal.kind && p.tier < goal.tier));
                run.build(goal.kind, slot);
            }
        }
        for challenge in level.challenges() {
            run.challenge(challenge);
        }
        for index in 0..level.order_count() {
            let order = level.order(index).unwrap();
            for _ in 0..4 {
                if run.island.ready(&order.goods) {
                    break;
                }
                for (good, count) in order.goods {
                    run.supply(good, count);
                }
            }
            run.walk_to(terrain::HALL_DOOR, 1.1);
            assert!(
                run.island.pack_order(level),
                "{}: {}",
                level.name,
                order.title
            );
            run.walk_to(run.terrain.outpost, reach(Target::Outpost));
            assert!(run.island.deliver_order(level));
        }
        let (good, count) = level.reserve();
        run.supply(good, count);
        assert!(
            run.island.victory(level),
            "{} ({index}): {:?}",
            level.name,
            run.island
        );
        run.island.completed = true;
        let encoded = serde_json::to_string(&run.island).unwrap();
        let restored: Island = serde_json::from_str(&encoded).unwrap();
        assert!(restored.completed && restored.victory(level));
        assert_eq!(restored.stores, run.island.stores);
        assert_eq!(restored.position, run.island.position);
        total_visits += run.visits;
        total_cycles += run.rounds;
        println!(
            "{} {:02}/12 · {} Wege · {} Arbeitsgänge",
            level.region.name(),
            level.stage + 1,
            run.visits,
            run.rounds
        );
    }
    assert!(total_visits > 600 && total_cycles > 400);
}

#[test]
fn the_trade_harbor_respects_positions_and_a_crossing_pays_once_after_reload() {
    for region in Region::ALL {
        let index = region as usize * CORE_HARBORS + 8;
        let mut a = Adventure::default();
        a.open(index, true);
        a.screen = Screen::Walk;
        let map = a.terrain.clone().unwrap();
        let offer = map.level.export(Export::Regular).unwrap();
        assert!(
            map.route(
                terrain::HALL_DOOR,
                map.trade_pier,
                1.4,
                &a.active().unwrap().lots
            )
            .is_some()
        );
        a.active_mut().unwrap().add(offer.good, offer.units);
        let mut game = Game::default();
        let mut campaign = Campaign::default();
        act(
            Command::PackExport(Export::Regular),
            &mut a,
            &mut game,
            &mut campaign,
        );
        assert_eq!(a.waypoint, Some(Target::TradeHarbor));
        assert_eq!(a.active().unwrap().amount(offer.good), 0);
        act(Command::SellExport, &mut a, &mut game, &mut campaign);
        assert!(a.active().unwrap().market.crossing.is_none());
        a.active_mut().unwrap().position = map.trade_pier.to_array();
        act(Command::SellExport, &mut a, &mut game, &mut campaign);
        let island = a.active_mut().unwrap();
        assert_eq!(island.tick_export(map.level, 7.0), None);
        let state = serde_json::to_vec(island).unwrap();
        let mut restored: Island = serde_json::from_slice(&state).unwrap();
        assert_eq!(
            restored.tick_export(map.level, offer.seconds),
            Some(offer.marks)
        );
        assert_eq!(restored.tick_export(map.level, offer.seconds), None);
        assert_eq!(restored.market.marks, offer.marks);
        *a.active_mut().unwrap() = restored;
        a.active_mut().unwrap().position = terrain::HALL_DOOR.to_array();
        act(Command::BuyImports, &mut a, &mut game, &mut campaign);
        assert_eq!(a.active().unwrap().market.marks, offer.marks);
        assert!(a.active().unwrap().cargo.is_none());

        a.active_mut().unwrap().position = map.trade_pier.to_array();
        act(Command::BuyImports, &mut a, &mut game, &mut campaign);
        assert_eq!(a.waypoint, Some(Target::Hall));
        let island = a.active().unwrap();
        assert_eq!(island.amount(Good::Imports), 0);
        assert_eq!(island.market.marks, offer.marks - IMPORT_PRICE);
        assert_eq!(island.cargo.unwrap().units, IMPORT_UNITS);
        let parcel_save = serde_json::to_vec(island).unwrap();
        *a.active_mut().unwrap() = serde_json::from_slice(&parcel_save).unwrap();
        act(Command::Use(Target::Hall), &mut a, &mut game, &mut campaign);
        assert_eq!(a.active().unwrap().amount(Good::Imports), 0);
        a.active_mut().unwrap().position = terrain::HALL_DOOR.to_array();
        act(Command::Use(Target::Hall), &mut a, &mut game, &mut campaign);
        let island = a.active().unwrap();
        assert_eq!(island.amount(Good::Imports), IMPORT_UNITS);
        assert!(island.cargo.is_none());
        assert!(!island.market.blueprint);
    }
}

#[test]
fn open_menus_refresh_when_an_encounter_appears_or_a_ship_returns() {
    let mut adventure = Adventure::default();
    adventure.open(8, true);
    adventure.screen = Screen::Mission;
    let mut game = Game::default();
    let mut campaign = Campaign::default();
    let level = adventure.terrain.as_ref().unwrap().level;
    let island = adventure.active_mut().unwrap();
    island.lots[0] = Some(Property {
        kind: Build::Harbor(level.home()),
        tier: 1,
    });
    island.encounters.elapsed = 39.94;
    let stock = island.stores;
    adventure.group = 4;
    game.dirty = false;
    process_work(&mut adventure, &mut game, &mut campaign, 0.12);
    assert!(game.dirty);
    let island = adventure.active_mut().unwrap();
    assert_eq!(island.stores, stock);
    assert_eq!(island.encounters.visits[0].status, EncounterStatus::Offered);
    let offer = level.export(Export::Regular).unwrap();
    island.add(offer.good, offer.units);
    assert!(island.pack_export(level, Export::Regular));
    assert!(island.launch_export(level));
    island.market.crossing.as_mut().unwrap().remaining = 0.05;

    adventure.group = 5;
    game.dirty = false;
    process_work(&mut adventure, &mut game, &mut campaign, 0.12);
    assert!(game.dirty);
    assert_eq!(adventure.screen, Screen::Mission);
    let island = adventure.active().unwrap();
    assert_eq!(island.stores, stock);
    assert_eq!(island.market.marks, offer.marks);
    assert!(island.market.crossing.is_none());
}

#[test]
fn every_resource_and_landmark_is_on_land_and_outside_the_plots() {
    for index in 0..LEVELS {
        let level = Level::at(index);
        let map = Terrain::new(level);
        assert!(map.walkable(Vec2::new(0.0, 3.2), &vec![None; level.plots()]));
        for good in Good::RAW {
            assert!(map.deposits.iter().any(|d| d.kind == good));
        }
        for p in &map.plots {
            assert!(map.accessible(*p));
            assert!(p.length() > 3.75);
        }
        for deposit in &map.deposits {
            assert!(
                map.accessible(deposit.at),
                "{}: {:?} im Wasser",
                level.name,
                deposit.kind
            );
            assert!(
                map.plots.iter().all(|plot| plot.distance(deposit.at) > 2.2),
                "{}: {:?} überlappt mit einem Bauplatz",
                level.name,
                deposit
            );
        }
        if level.plan().is_some() {
            assert!(map.accessible(map.shrine));
            assert!(map.plots.iter().all(|plot| plot.distance(map.shrine) > 3.0));
        }
        if level.expedition() {
            assert!(map.accessible(map.relic));
            assert!(
                map.height(map.relic) > 3.4,
                "{}: das Fundstück liegt im Flachland",
                level.name
            );
        }
        if level.order_count() > 0 {
            assert!(map.accessible(map.outpost));
            assert!(
                map.plots
                    .iter()
                    .all(|plot| plot.distance(map.outpost) > 3.1)
            );
        }
    }
}

#[test]
fn the_last_stop_pauses_a_workshop_without_consuming_inputs_again() {
    let mut adventure = Adventure::default();
    adventure.open(0, true);
    adventure.active_mut().unwrap().stores.fill(0);
    adventure.screen = Screen::Lot(2);
    let map = adventure.terrain.clone().unwrap();
    let task = Task::Produce(2);
    let island = adventure.active_mut().unwrap();
    for lot in &mut island.lots[..2] {
        *lot = Some(Property {
            kind: Build::Harbor(map.level.home()),
            tier: 1,
        });
    }
    island.lots[2] = Some(Property {
        kind: Build::Sawmill,
        tier: 1,
    });
    island.position = (map.plots[2] + Vec2::Y * 2.4).to_array();
    island.add(Good::Wood, 2);
    island.add(Good::Food, 1);
    assert!(island.assign(task, &map));
    assert!(island.assign(task, &map));
    assert!(island.start_production(&map, 2));
    let mut game = Game::default();
    let mut save = Campaign::default();
    act(
        Command::Assign(task, false),
        &mut adventure,
        &mut game,
        &mut save,
    );
    let island = adventure.active_mut().unwrap();
    assert!(island.batch(2).unwrap().working());
    island.tick_production(&map, 1.0);
    let left = island.batch(2).unwrap().left;
    act(
        Command::Assign(task, false),
        &mut adventure,
        &mut game,
        &mut save,
    );
    let island = adventure.active().unwrap();
    assert_eq!(island.assignment(task), 0);
    let mut saved = serde_json::to_value(island).unwrap();
    let mut loaded: Island = serde_json::from_value(saved.clone()).unwrap();
    assert!(!loaded.batch(2).unwrap().working());
    assert!(!loaded.tick_production(&map, left + 10.0));
    assert_eq!(loaded.batch(2).unwrap().left, left);
    assert_eq!(loaded.amount(Good::Boards), 0);
    assert_eq!(loaded.amount(Good::Wood), 0);
    assert_eq!(loaded.amount(Good::Food), 0);

    // Old saves with a batch in progress had no pause state.
    saved["batches"][2]
        .as_object_mut()
        .unwrap()
        .remove("paused");
    let old: Island = serde_json::from_value(saved).unwrap();
    assert!(old.batch(2).unwrap().working());
    *adventure.active_mut().unwrap() = loaded;
    act(Command::Work(2), &mut adventure, &mut game, &mut save);
    let island = adventure.active_mut().unwrap();
    assert!(island.batch(2).unwrap().working());
    assert!(island.tick_production(&map, left + 0.1));
    assert_eq!(island.amount(Good::Boards), 4);
    assert!(island.batch(2).is_none());
}

#[test]
fn empty_inventory_stops_work_without_spending_and_starts_again_at_night() {
    let mut run = Expedition::start(0);
    let level = run.terrain.level;
    let home = run.build(Build::Harbor(level.home()), None);
    let saw = run.build(Build::Sawmill, None);
    let work = Task::Produce(saw);
    assert!(run.island.assign(work, &run.terrain));
    assert!(!run.island.assign(Task::Produce(home), &run.terrain));
    let before = run.island.stores;
    run.island.tick_production(&run.terrain, 1.0);
    assert_eq!(run.island.stores, before);
    run.island.phase = 0.05;
    run.supply(Good::Wood, 2);
    run.supply(Good::Food, 1);
    run.island.tick_production(&run.terrain, 0.1);
    assert_eq!(run.island.amount(Good::Boards), 0);
    let duration = run.island.batch(saw).unwrap().duration;
    run.island.tick_production(&run.terrain, duration + 0.01);
    assert_eq!(run.island.amount(Good::Boards), 4);
    assert!(run.island.unassign(work));
}

#[test]
fn nili_finishes_the_work_animation_then_unloads_once() {
    let mut adventure = Adventure::default();
    adventure.open(0, true);
    adventure.active_mut().unwrap().stores.fill(0);
    adventure.screen = Screen::Walk;
    let mut campaign = Campaign::default();
    let mut game = Game::default();
    game.view = View::Adventure;
    let target = Target::Deposit(0);
    let at = adventure.target_position(target).unwrap() + Vec2::X;
    adventure.active_mut().unwrap().position = at.to_array();
    act(
        Command::Use(target),
        &mut adventure,
        &mut game,
        &mut campaign,
    );
    assert!(adventure.harvesting.is_some());
    process_work(&mut adventure, &mut game, &mut campaign, 0.17);
    assert!(adventure.active().unwrap().cargo.is_none());
    for _ in 0..24 {
        process_work(&mut adventure, &mut game, &mut campaign, 0.17);
    }
    let island = adventure.active().unwrap();
    assert_eq!(island.amount(Good::Wood), 0);
    assert_eq!(island.cargo.unwrap().units, logistics::NILI_CAPACITY);
    assert!(adventure.target_position(target).is_none());
    act(
        Command::Use(Target::Hall),
        &mut adventure,
        &mut game,
        &mut campaign,
    );
    assert!(adventure.active().unwrap().cargo.is_some());
    adventure.active_mut().unwrap().position = terrain::HALL_DOOR.to_array();
    act(
        Command::Use(Target::Hall),
        &mut adventure,
        &mut game,
        &mut campaign,
    );
    act(
        Command::Use(Target::Hall),
        &mut adventure,
        &mut game,
        &mut campaign,
    );
    assert!(adventure.active().unwrap().cargo.is_none());
    assert_eq!(
        adventure.active().unwrap().amount(Good::Wood),
        logistics::NILI_CAPACITY
    );
}

#[test]
fn a_citizen_walks_extracts_and_returns_with_saved_cargo() {
    let mut run = Expedition::start(3);
    let level = run.terrain.level;
    run.build(Build::Harbor(level.home()), None);
    let site = run
        .island
        .available_near(&run.terrain, Good::Stone, terrain::HALL_DOOR)
        .unwrap();
    let task = Task::Gather(site);
    assert!(run.island.assign(task, &run.terrain));
    let before = run.island.amount(Good::Stone);
    for _ in 0..1200 {
        run.island.tick_hauling(&run.terrain, 0.10);
        if run.island.hauls[0].cargo.is_some() {
            break;
        }
    }
    let haul = &run.island.hauls[0];
    let load = haul.cargo.unwrap();
    assert_eq!(run.island.amount(Good::Stone), before);
    assert!(Vec2::from_array(haul.position).distance(terrain::HALL_DOOR) > 2.0);
    let snapshot = serde_json::to_string(&run.island).unwrap();
    let mut restored: Island = serde_json::from_str(&snapshot).unwrap();
    restored.prepare_logistics(&run.terrain);
    for _ in 0..1200 {
        restored.tick_hauling(&run.terrain, 0.10);
        if restored.amount(Good::Stone) > before {
            break;
        }
    }
    assert_eq!(restored.assignment(task), 1);
    assert!(restored.hauls[0].cargo.is_none());
    assert_eq!(restored.amount(Good::Stone), before + load.units);
    assert_eq!(
        restored.remaining(&run.terrain, site),
        run.island.remaining(&run.terrain, site)
    );
}

#[test]
fn an_overflowing_haul_stops_and_preserves_its_remainder_at_the_hall() {
    for space in [0, 2] {
        let mut run = Expedition::start(0);
        let kind = Good::Wood;
        let region = run.terrain.level;
        run.build(Build::Harbor(region.home()), None);
        let task = Task::Gather(0);
        assert_eq!(run.terrain.deposits[0].kind, kind);
        let staff = run.island.available_staff();
        assert!(run.island.assign(task, &run.terrain));
        for _ in 0..1600 {
            run.island.tick_hauling(&run.terrain, 0.10);
            if run.island.hauls[0].cargo.is_some() {
                break;
            }
        }
        let load = run.island.hauls[0].cargo.unwrap();
        let count = run.island.amount(kind);
        let fill = run.island.free_storage() - space;
        assert_eq!(run.island.add(Good::Stone, fill), fill);
        for _ in 0..1600 {
            run.island.tick_hauling(&run.terrain, 0.10);
            if run.island.workers.is_empty() {
                break;
            }
        }
        assert_eq!(run.island.available_staff(), staff);
        assert!(run.island.hauls.is_empty());
        assert_eq!(run.island.amount(kind), count + space);
        let outside = load.units - space;
        assert_eq!(run.island.overflow_total(), u32::from(outside));
        assert_eq!(run.island.store_overflow(kind), 0);
        let mut restored: Island =
            serde_json::from_slice(&serde_json::to_vec(&run.island).unwrap()).unwrap();
        let space = restored.discard_stock(Good::Stone);
        assert_eq!(restored.store_overflow(kind), space.min(outside));
        assert_eq!(
            restored.overflow_total(),
            u32::from(outside.saturating_sub(space))
        );
        assert!(restored.workers.is_empty());
    }
}

#[test]
fn stopping_a_gatherer_is_immediate_during_work_and_while_carrying() {
    let mut run = Expedition::start(0);
    let region = run.terrain.level;
    run.build(Build::Harbor(region.home()), None);
    let task = Task::Gather(0);
    let before = run.island.remaining(&run.terrain, 0);
    assert!(run.island.assign(task, &run.terrain));
    for _ in 0..1600 {
        run.island.tick_hauling(&run.terrain, 0.10);
        if run.island.hauls[0].work > 0.0 {
            break;
        }
    }
    assert!(run.island.hauls[0].work > 0.0 && run.island.hauls[0].cargo.is_none());
    assert!(run.island.unassign(task));
    assert_eq!(run.island.assignment(task), 0);
    assert_eq!(run.island.remaining(&run.terrain, 0), before);
    assert!(run.island.dropped.is_empty());

    assert!(run.island.assign(task, &run.terrain));
    for _ in 0..1600 {
        run.island.tick_hauling(&run.terrain, 0.10);
        if run.island.hauls[0].cargo.is_some() {
            break;
        }
    }
    let load = run.island.hauls[0].cargo.unwrap();
    let position = run.island.hauls[0].position;
    let warehouse = run.island.amount(load.kind);
    assert!(run.island.unassign(task));
    assert!(run.island.hauls.is_empty());
    assert!(run.island.workers.is_empty());
    let mut restored: Island =
        serde_json::from_slice(&serde_json::to_vec(&run.island).unwrap()).unwrap();
    assert_eq!(
        restored.dropped_load(0),
        Some(DroppedLoad {
            cargo: load,
            position
        })
    );
    assert_eq!(restored.amount(load.kind), warehouse);
    assert_eq!(restored.pick_up_load(0), Some(load));
    assert_eq!(restored.cargo, Some(load));
    assert!(restored.pick_up_load(0).is_none());
}

#[test]
fn the_left_stick_press_toggles_storage_and_allows_sorting() {
    use bevy::ecs::system::SystemState;
    let mut world = World::new();
    let mut state = SystemState::<(ui::FocusButtons, ui::WalkPad)>::new(&mut world);
    let (buttons, pad) = state.get(&world);
    let mut a = Adventure::default();
    a.open(0, true);
    a.active_mut().unwrap().stores.fill(0);
    a.screen = Screen::Walk;
    let mut game = Game::default();
    let mut save = Campaign::default();
    let mut controls = Controls::default();
    controls.pressed = controls::L3;
    let window = Window {
        focused: true,
        ..default()
    };
    let hud = Hud::default();
    let mouse = ButtonInput::default();
    let touches = Touches::default();
    a.active_mut().unwrap().add(Good::Stone, 10);
    step(
        &mut a, &mut game, &mut save, &controls, &buttons, None, &hud, &window, None, &mouse,
        &touches, &pad, 0.0,
    );
    assert_eq!(a.screen, Screen::Storage);
    act(
        Command::ClearStock(Good::Stone),
        &mut a,
        &mut game,
        &mut save,
    );
    assert_eq!(a.active().unwrap().amount(Good::Stone), 5);
    step(
        &mut a, &mut game, &mut save, &controls, &buttons, None, &hud, &window, None, &mouse,
        &touches, &pad, 0.0,
    );
    assert_eq!(a.screen, Screen::Walk);
}

#[test]
fn a_full_hall_keeps_the_remainder_on_nili_and_a_warehouse_expands_capacity() {
    let level = Level::at(0);
    let terrain = Terrain::new(level);
    let mut island = Island::new(level);
    assert_eq!(island.add(Good::Stone, HALL_STORAGE - 3), HALL_STORAGE - 3);
    assert_eq!(island.carry_resource(&terrain, 0).unwrap().units, 10);
    assert_eq!(island.unload().unwrap().units, 3);
    assert!(island.unload().is_none());
    assert_eq!(island.cargo.unwrap().units, 7);
    assert_eq!(island.discard_stock(Good::Stone), 5);
    assert_eq!(island.unload().unwrap().units, 5);
    assert_eq!(island.cargo.unwrap().units, 2);
    assert!(island.unload().is_none());

    let mut run = Expedition::start(0);
    run.build(Build::Harbor(crate::model::Kind::Storehouse), None);
    assert_eq!(run.island.storage_capacity(), HALL_STORAGE + 36);
}

#[test]
fn building_from_the_hand_uses_no_storage_and_requires_time() {
    let mut run = Expedition::start(0);
    let level = run.terrain.level;
    let home = Build::Harbor(level.home());
    assert!(run.island.plan_build(level, 2, home));
    assert!(run.island.lots[2].is_none());
    assert!(
        run.island
            .tick_construction(&run.terrain, 20.0, Some(2))
            .1
            .is_empty()
    );
    assert_eq!(run.island.add(Good::Stone, HALL_STORAGE), HALL_STORAGE);
    let wood = run.island.carry_resource(&run.terrain, 0).unwrap();
    assert!(run.island.unload().is_none());
    let laid = run.island.drop_building_load(2).unwrap();
    assert_eq!(laid.kind, Good::Wood);
    assert!(laid.units > 0);
    assert_eq!(run.island.raw_stock(), HALL_STORAGE);
    assert_eq!(
        run.island.cargo.map_or(0, |remainder| remainder.units),
        wood.units - laid.units
    );
    for (good, _) in home.cost(1) {
        let need = run.island.site(2).unwrap().missing(good);
        if need > 0 {
            run.island.cargo = Some(super::logistics::Cargo {
                kind: good,
                units: need,
            });
            assert_eq!(run.island.drop_building_load(2).unwrap().units, need);
        }
    }
    let duration = run.island.site(2).unwrap().seconds();
    assert!(
        run.island
            .tick_construction(&run.terrain, duration * 0.6, Some(2))
            .1
            .is_empty()
    );
    assert_eq!(
        run.island
            .tick_construction(&run.terrain, duration * 0.5, Some(2))
            .1,
        [2]
    );
    assert!(run.island.plan_build(level, 2, home));
    assert!(run.island.site(2).unwrap().seconds() > duration);
}

#[test]
fn builders_walk_materials_out_and_a_second_builder_speeds_up_work() {
    let mut run = Expedition::start(0);
    let level = run.terrain.level;
    let home = Build::Harbor(level.home());
    run.build(home, None);
    let lot = 4;
    for (good, count) in home.cost(1) {
        assert_eq!(run.island.add(good, count), count);
    }
    assert!(run.island.plan_build(level, lot, home));
    let mut solo = run.island.clone();
    let mut team = run.island;
    assert!(team.with_crew(lot, 1));
    let walks = |island: &mut Island| {
        island.tick_construction(&run.terrain, 0.12, None);
        island.tick_construction(&run.terrain, 0.12, None);
        assert!(
            island
                .builders
                .iter()
                .any(|builder| builder.walk.cargo.is_some())
        );
        assert!(
            island
                .site(lot)
                .unwrap()
                .materials
                .iter()
                .all(|&units| units == 0)
        );
        (0..650)
            .find(|_| {
                island.tick_construction(&run.terrain, 0.12, None);
                island.lots[lot].is_some()
            })
            .expect("construction must complete")
    };
    assert!(walks(&mut team) < walks(&mut solo));
}

#[test]
fn couriers_finish_a_delivery_once_after_save_and_reload() {
    for region in 0..5 {
        let mut run = Expedition::start(region * CORE_HARBORS + 1);
        let level = run.terrain.level;
        let order = level.order(0).unwrap();
        run.island.lots[0] = Some(Property {
            kind: Build::Harbor(level.home()),
            tier: 1,
        });
        for (good, count) in order.goods {
            assert_eq!(run.island.add(good, count), count);
        }
        assert!(run.island.send_courier(level));
        assert!(!run.island.pack_order(level));
        assert_eq!(run.island.orders_delivered, 0);
        for _ in 0..12 {
            run.island.tick_courier(&run.terrain, 0.12);
        }
        let first_leg = run.island.courier.as_ref().unwrap().walk.position;
        assert_ne!(first_leg, terrain::HALL_DOOR.to_array());
        let snapshot = serde_json::to_vec(&run.island).unwrap();
        let mut restored: Island = serde_json::from_slice(&snapshot).unwrap();
        for _ in 0..1800 {
            restored.tick_courier(&run.terrain, 0.12);
            if restored.courier.is_none() {
                break;
            }
        }
        assert_eq!(restored.orders_delivered, 1, "{}", level.name);
        assert!(restored.courier.is_none());
        assert_eq!(restored.assigned_staff(), 0);
    }
}

#[test]
fn nordic_fish_requires_a_coastal_hut_a_worker_and_a_completed_trip() {
    use crate::model::Kind;
    let mut run =
        Expedition::start(Region::Nordic.start() / crate::campaign::REGION_SIZE * CORE_HARBORS);
    let level = run.terrain.level;
    assert!(!run.terrain.fishing.is_empty());
    run.build(Build::Harbor(level.home()), None);
    let lot = run.build(Build::Harbor(Kind::Fishery), None);
    assert!(level.coastal(lot));
    assert!(
        run.terrain
            .fishing
            .iter()
            .all(|place| run.terrain.shore(place.at) < 0.0)
    );
    run.supply(Good::Food, 1);
    assert!(!run.island.start_production(&run.terrain, lot));
    assert!(run.island.assign(Task::Produce(lot), &run.terrain));
    let fish_at_sea = run.island.fish_left.iter().sum::<u16>();
    assert!(run.island.start_production(&run.terrain, lot));
    let trip = run.island.batch(lot).unwrap();
    assert!(trip.fishing.is_some());
    assert!(trip.duration > Build::Sawmill.recipe(1, level.region).unwrap().seconds);
    run.island
        .tick_production(&run.terrain, trip.duration * 0.45);
    assert_eq!(run.island.amount(Good::Fish), 0);
    assert!(run.island.unassign(Task::Produce(lot)));
    let left = run.island.batch(lot).unwrap().left;
    assert!(!run.island.tick_production(&run.terrain, trip.duration));
    assert_eq!(run.island.batch(lot).unwrap().left, left);
    assert!(!run.island.start_production(&run.terrain, lot));
    let saved = serde_json::to_vec(&run.island).unwrap();
    let mut loaded: Island = serde_json::from_slice(&saved).unwrap();
    assert!(loaded.assign(Task::Produce(lot), &run.terrain));
    loaded.tick_production(&run.terrain, trip.duration);
    assert_eq!(loaded.amount(Good::Fish), trip.output.units);
    assert_eq!(
        loaded.fish_left.iter().sum::<u16>(),
        fish_at_sea - trip.output.units
    );
}

#[test]
fn an_older_island_keeps_stored_material_when_the_inventory_grows() {
    let level = Level::at(0);
    let mut value = serde_json::to_value(Island::new(level)).unwrap();
    let supplies = value["stores"].as_array_mut().unwrap();
    supplies.truncate(14);
    supplies[Good::Stone as usize] = serde_json::json!(32);
    for key in [
        "cargo",
        "remaining",
        "hauls",
        "shipment",
        "orders_delivered",
        "fish_left",
        "batches",
    ] {
        value.as_object_mut().unwrap().remove(key);
    }
    let restored: Island = serde_json::from_value(value).unwrap();
    assert_eq!(restored.amount(Good::Stone), 32);
    assert_eq!(restored.amount(Good::Fish), 0);
}

#[test]
fn a_finished_building_pushes_walkers_out_and_the_courier_still_delivers() {
    let mut run = Expedition::start(CORE_HARBORS + 1);
    let level = run.terrain.level;
    run.build(Build::Harbor(level.home()), None);
    run.build(Build::Harbor(level.home()), None);
    let lot = run.island.lots.iter().position(Option::is_none).unwrap();
    let plot = run.terrain.plots[lot];
    let home = Build::Harbor(level.home());
    assert!(run.island.plan_build(level, lot, home));
    assert!(run.island.with_crew(lot, -1));
    for (good, count) in home.cost(1) {
        run.island.cargo = Some(super::logistics::Cargo {
            kind: good,
            units: count,
        });
        assert!(run.island.drop_building_load(lot).is_some());
    }
    let order = level.order(0).unwrap();
    for (good, count) in order.goods {
        assert_eq!(run.island.add(good, count), count);
    }
    assert!(run.island.send_courier(level));
    let gatherer = Task::Gather(0);
    assert!(run.island.assign(gatherer, &run.terrain));
    // Everybody stands on the unfinished site, which is still open ground.
    let inside = (plot + Vec2::new(0.3, -0.2)).to_array();
    run.island.courier.as_mut().unwrap().walk.position = plot.to_array();
    run.island.hauls[0].position = inside;
    run.island.position = inside;
    run.island.drop_load(logistics::DroppedLoad {
        cargo: super::logistics::Cargo {
            kind: Good::Stone,
            units: 3,
        },
        position: plot.to_array(),
    });
    let seconds = run.island.site(lot).unwrap().seconds();
    let (_, completed) = run
        .island
        .tick_construction(&run.terrain, seconds + 0.03, Some(lot));
    assert_eq!(completed, [lot]);
    let lots = run.island.lots.clone();
    let terrain = run.terrain.clone();
    let outside = |at: [f32; 2]| {
        let at = Vec2::from_array(at);
        !Terrain::inside_building(at - plot) && terrain.walkable(at, &lots)
    };
    assert!(outside(run.island.courier.as_ref().unwrap().walk.position));
    assert!(outside(run.island.hauls[0].position));
    assert!(outside(run.island.position));
    assert!(outside(run.island.dropped_load(0).unwrap().position));
    for _ in 0..2400 {
        run.island.tick_courier(&run.terrain, 0.12);
        if run.island.courier.is_none() {
            break;
        }
    }
    assert_eq!(run.island.orders_delivered, 1);
    assert!(run.island.courier.is_none());

    // Saves from before the fix are repaired when the island is loaded.
    run.island.hauls[0].position = plot.to_array();
    let mut restored: Island =
        serde_json::from_slice(&serde_json::to_vec(&run.island).unwrap()).unwrap();
    restored.prepare_logistics(&run.terrain);
    assert!(outside(restored.hauls[0].position));
}

#[test]
fn a_damaged_island_keeps_the_others_and_the_original_file_as_a_backup() {
    let mut first = Island::new(Level::at(0));
    first.completed = true;
    let mut drifted = Island::new(Level::at(1));
    drifted.position = [900.0, 900.0];
    drifted.add(Good::Wood, 7);
    let mut islands = vec![serde_json::Value::Null; LEVELS];
    islands[0] = serde_json::to_value(&first).unwrap();
    islands[1] = serde_json::to_value(&drifted).unwrap();
    islands[2] = serde_json::json!({ "index": 2, "lots": "kaputt" });
    let text = serde_json::json!({ "version": 1, "last": 1, "islands": islands }).to_string();
    let dir = std::env::temp_dir().join(format!("nililane-abenteuer-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let path = dir.join(BOOK_FILE);
    fs::write(&path, &text).unwrap();

    let book = Book::load(&path);
    assert!(book.islands[0].as_ref().unwrap().completed);
    let island = book.islands[1].as_ref().unwrap();
    assert_eq!(island.position, terrain::HALL_DOOR.to_array());
    assert_eq!(island.amount(Good::Wood), 7);
    assert!(book.islands[2].is_none());
    assert_eq!(book.last, Some(1));
    assert_eq!(
        fs::read_to_string(path.with_extension("bak")).unwrap(),
        text
    );

    fs::write(&path, "{ kaputt").unwrap();
    let book = Book::load(&path);
    assert!(book.islands.iter().all(Option::is_none));
    assert_eq!(
        fs::read_to_string(path.with_extension("bak")).unwrap(),
        "{ kaputt"
    );
    fs::remove_dir_all(&dir).unwrap();

    // The campaign still remembers islands whose save went missing.
    let adventure = Adventure {
        book: Book::default(),
        ..Adventure::default()
    };
    let mut campaign = Campaign::default();
    campaign.reward_adventure(4);
    assert!(!adventure.unlocked(5));
    assert!(!adventure.restore_rewards(&mut campaign));
    assert!(adventure.unlocked(5));
    assert!(!adventure.unlocked(6));
}

#[test]
fn later_visitors_wait_for_progress_come_back_with_new_events_and_ignored_fires_go_out() {
    let level = (0..LEVELS)
        .map(Level::at)
        .find(|level| {
            level.encounter_count() == encounters::SLOTS
                && level
                    .encounter(0)
                    .is_some_and(|spec| spec.event == Event::Fire)
        })
        .unwrap();
    let mut island = Island::new(level);
    island.lots[0] = Some(Property {
        kind: Build::Harbor(level.home()),
        tier: 1,
    });
    assert_eq!(island.update_encounters(level, 400.0).offered, [0]);
    let stock = island.stores;
    assert!(island.update_encounters(level, 149.0).burned_out.is_empty());
    assert_eq!(island.update_encounters(level, 1.5).burned_out, [0]);
    assert_eq!(
        island.encounters.visits[0].status,
        EncounterStatus::Finished
    );
    assert_eq!(island.stores, stock);

    assert!(island.update_encounters(level, 200.0).offered.is_empty());
    assert_eq!(island.update_encounters(level, 41.0).offered, [0]);
    let visit = island.encounters.visits[0];
    assert_eq!(visit.status, EncounterStatus::Offered);
    assert!(visit.round > 0);
    let next = island.encounter(level, 0).unwrap();
    assert_ne!(next.event, Event::Fire);
    for slot in 1..encounters::SLOTS {
        assert_ne!(level.encounter(slot).unwrap().event, next.event);
        assert_eq!(
            island.encounters.visits[slot].status,
            EncounterStatus::Hidden
        );
    }
    let saved: Island = serde_json::from_slice(&serde_json::to_vec(&island).unwrap()).unwrap();
    assert_eq!(saved.encounter(level, 0).unwrap().event, next.event);
    let old: encounters::Visit =
        serde_json::from_str(r#"{"status":"Finished","since":3.0}"#).unwrap();
    assert_eq!(old.round, 0);

    for goal in level.goals() {
        for _ in island.progress(goal)..goal.count {
            let free = (0..island.lots.len())
                .find(|&lot| island.lots[lot].is_none() && goal.kind.fits(level, lot))
                .unwrap();
            island.lots[free] = Some(Property {
                kind: goal.kind,
                tier: goal.tier,
            });
        }
    }
    assert_eq!(island.update_encounters(level, 0.1).offered, [1, 2]);
}

#[test]
fn demolishing_a_home_counts_builders_and_the_coast_stays_free_for_fish() {
    let mut a = Adventure {
        book: Book::default(),
        ..Adventure::default()
    };
    a.open(0, true);
    let mut game = Game::default();
    let mut save = Campaign::default();
    let map = a.terrain.clone().unwrap();
    let home = Build::Harbor(map.level.home());
    let island = a.active_mut().unwrap();
    island.lots[0] = Some(Property {
        kind: home,
        tier: 1,
    });
    for (good, units) in home.cost(1) {
        island.add(good, units);
    }
    assert!(island.plan_build(map.level, 1, home));
    island.tick_construction(&map, 0.1, None);
    assert_eq!(island.builders.len(), 1);
    a.screen = Screen::Demolish(0);
    act(Command::Remove, &mut a, &mut game, &mut save);
    assert!(a.active().unwrap().lots[0].is_some());

    let level = Level::at(Region::Nordic as usize * CORE_HARBORS);
    let mut island = Island::new(level);
    let coast = level.inland_plots();
    assert!(island.coast_needed(level, coast));
    assert!(!island.coast_needed(level, 0));
    island.lots[coast] = Some(Property {
        kind: Build::Harbor(crate::model::Kind::Fishery),
        tier: 1,
    });
    assert!(!island.coast_needed(level, coast + 1));
}

#[test]
fn nili_tops_up_at_a_nearby_node_and_helps_in_a_running_workshop() {
    let mut a = Adventure {
        book: Book::default(),
        ..Adventure::default()
    };
    a.open(CORE_HARBORS + 4, false);
    a.screen = Screen::Walk;
    let mut game = Game::default();
    let mut save = Campaign::default();
    let map = a.terrain.clone().unwrap();
    let (first, second) = (0..map.deposits.len())
        .filter(|&id| map.deposits[id].kind == Good::Wood && map.deposits[id].units() < 10)
        .find_map(|id| {
            let near = (0..map.deposits.len()).find(|&other| {
                other != id
                    && map.deposits[other].kind == Good::Wood
                    && map.deposits[other].at.distance(map.deposits[id].at) < 5.0
            })?;
            Some((id, near))
        })
        .unwrap();
    let start = map.deposits[first].at + Vec2::new(0.0, 1.2);
    a.active_mut().unwrap().position = start.to_array();
    act(
        Command::Use(Target::Deposit(first)),
        &mut a,
        &mut game,
        &mut save,
    );
    assert!(a.harvesting.is_some());
    for _ in 0..20 {
        process_work(&mut a, &mut game, &mut save, 0.17);
    }
    let island = a.active().unwrap();
    let carried = island.cargo.unwrap().units;
    assert!(carried < island.capacity());
    let Some(Target::Deposit(next)) = a.waypoint else {
        panic!("{:?}", a.waypoint);
    };
    assert_eq!(map.deposits[next].kind, Good::Wood);
    assert!(next == second || map.deposits[next].at.distance(start) <= 8.0);
    assert!(game.note.contains("Platz für"), "{}", game.note);

    // Working along shortens a running batch.
    let island = a.active_mut().unwrap();
    island.cargo = None;
    island.lots[0] = Some(Property {
        kind: Build::Harbor(map.level.home()),
        tier: 1,
    });
    island.lots[1] = Some(Property {
        kind: Build::Sawmill,
        tier: 1,
    });
    island.add(Good::Wood, 4);
    island.add(Good::Food, 2);
    assert!(island.assign(Task::Produce(1), &map));
    assert!(island.start_production(&map, 1));
    island.position = (map.plots[1] + Vec2::new(0.0, 2.3)).to_array();
    let mut alone = island.clone();
    a.waypoint = None;
    act(Command::Use(Target::Plot(1)), &mut a, &mut game, &mut save);
    assert_eq!(a.building, Some(1));
    process_work(&mut a, &mut game, &mut save, 0.15);
    alone.tick_production(&map, 0.15);
    let helped = a.active().unwrap().batch(1).unwrap().left;
    let solo = alone.batch(1).unwrap().left;
    assert!(helped < solo - 0.05, "{helped} {solo}");
}

#[test]
fn advice_names_one_next_step_from_the_first_open_goal() {
    for index in 0..LEVELS {
        let mut a = Adventure {
            book: Book::default(),
            ..Adventure::default()
        };
        a.open(index, false);
        let level = a.terrain.as_ref().unwrap().level;
        let advice = a.advice().unwrap();
        let Some(Target::Plot(lot)) = advice.target else {
            panic!("{}: {advice:?}", level.name);
        };
        assert!(a.active().unwrap().lots[lot].is_none());
        assert!(!level.coastal(lot), "{}", level.name);
        assert!(advice.text.starts_with("Plane"), "{}", advice.text);
        let watched = a.active().unwrap().watched_goods(level);
        assert!(watched.contains(&level.reserve().0), "{}", level.name);
        assert!(watched.len() <= 9);
    }

    let mut a = Adventure {
        book: Book::default(),
        ..Adventure::default()
    };
    a.open(CORE_HARBORS + 3, false);
    a.walkthrough = false;
    let map = a.terrain.clone().unwrap();
    let level = map.level;
    let home = Build::Harbor(level.home());
    let island = a.active_mut().unwrap();
    island.lots[0] = Some(Property {
        kind: home,
        tier: 1,
    });
    island.lots[1] = Some(Property {
        kind: home,
        tier: 1,
    });
    island.cargo = Some(super::logistics::Cargo {
        kind: Good::Wood,
        units: 4,
    });
    assert_eq!(a.advice().unwrap().target, Some(Target::Hall));
    assert_eq!(a.tutorial().unwrap().2, Target::Hall);

    // A site waiting for stone that the hall lacks sends Nili to the quarry.
    let island = a.active_mut().unwrap();
    island.cargo = None;
    assert!(island.plan_build(level, 2, Build::Sawmill));
    assert!(island.with_crew(2, -1));
    island.add(Good::Wood, 7);
    let advice = a.advice().unwrap();
    assert_eq!(advice.target, Some(Target::Hall), "{advice:?}");
    a.active_mut().unwrap().stores[Good::Wood as usize] = 0;
    let advice = a.advice().unwrap();
    let Some(Target::Deposit(id)) = advice.target else {
        panic!("{advice:?}");
    };
    assert_eq!(map.deposits[id].kind, Good::Wood);

    // A site waiting for boards asks to staff the sawmill, then to help there.
    let island = a.active_mut().unwrap();
    island.construction[2] = None;
    island.lots[2] = Some(Property {
        kind: Build::Sawmill,
        tier: 1,
    });
    assert!(island.plan_build(level, 3, Build::Forge));
    island.add(Good::Stone, 5);
    let advice = a.advice().unwrap();
    assert_eq!(advice.target, Some(Target::Plot(2)), "{advice:?}");
    assert!(
        advice.text.contains("braucht einen Bürger"),
        "{}",
        advice.text
    );
    let watched = a.active().unwrap().watched_goods(level);
    assert!(watched.contains(&Good::Tools), "{watched:?}");
    assert!(watched.contains(&Good::Boards), "{watched:?}");
    let island = a.active_mut().unwrap();
    island.add(Good::Wood, 2);
    island.add(Good::Food, 1);
    assert!(island.assign(Task::Produce(2), &map));
    assert!(island.start_production(&map, 2));
    assert!(island.can_help(2));
    let advice = a.advice().unwrap();
    assert_eq!(advice.target, Some(Target::Plot(2)), "{advice:?}");
    assert!(advice.text.contains("Hilf mit"), "{}", advice.text);
}

#[test]
fn milestones_cheer_for_goals_new_citizens_and_a_bigger_load() {
    let level = Level::at(CORE_HARBORS + 3);
    let mut island = Island::new(level);
    let before = Milestones::of(&island, level);
    island.lots[0] = Some(Property {
        kind: Build::Harbor(crate::model::Kind::Storehouse),
        tier: 1,
    });
    island.lots[1] = Some(Property {
        kind: Build::Harbor(level.home()),
        tier: 1,
    });
    assert_eq!(island.capacity(), logistics::NILI_CAPACITY + 2);
    let after = Milestones::of(&island, level);
    let toasts = cheers(&island, level, before, after);
    assert!(
        toasts.iter().any(|text| text.starts_with("Inselziel 1/")),
        "{toasts:?}"
    );
    assert!(
        toasts.iter().any(|text| text.contains("Bürger zieh")),
        "{toasts:?}"
    );
    assert!(
        toasts
            .iter()
            .any(|text| text.contains("Nili trägt jetzt bis zu 12")),
        "{toasts:?}"
    );
    assert!(cheers(&island, level, after, after).is_empty());
}

#[test]
fn advice_keeps_pointing_at_reachable_targets_while_islands_grow() {
    let mut a = Adventure {
        book: Book::default(),
        ..Adventure::default()
    };
    for index in (0..LEVELS).step_by(5) {
        let mut run = Expedition::start(index);
        run.requirements(2);
        a.open(index, true);
        *a.practice.as_mut().unwrap() = run.island;
        let advice = a.advice().unwrap();
        let level = a.terrain.as_ref().unwrap().level;
        if let Some(target) = advice.target {
            assert!(
                a.target_position(target).is_some(),
                "{}: {advice:?}",
                level.name
            );
        }
    }
}

#[test]
fn original_and_new_outfits_use_independent_bits_and_shared_rewards() {
    use crate::cosmetics::Cosmetic;
    let saved = r#"{"owned":1,"garment":"Sea","head":null}"#;
    let mut wardrobe: crate::cosmetics::Wardrobe = serde_json::from_str(saved).unwrap();
    assert!(wardrobe.wearing(Cosmetic::Sea));
    assert!(wardrobe.equip(Cosmetic::RoseFlask, 9));
    assert!(wardrobe.owns(Cosmetic::Sea));
    assert!(wardrobe.owns(Cosmetic::RoseFlask));
    assert!(wardrobe.wearing(Cosmetic::Sea));
    let result: crate::cosmetics::Wardrobe =
        serde_json::from_str(&serde_json::to_string(&wardrobe).unwrap()).unwrap();
    assert!(result.wearing(Cosmetic::RoseFlask));

    let mut save = Campaign::default();
    let item = Cosmetic::AegeanChiton;
    assert!(!save.cosmetic_available(item));
    let milestone = item.requires_adventure().unwrap();
    for index in 0..=milestone {
        save.reward_adventure(index);
    }
    save.reward_adventure(milestone);
    // Two stars for each island and one for the bronze medal of the explorer.
    assert_eq!(save.available_stars(), (milestone as u16 + 1) * 2 + 1);
    assert!(save.cosmetic_available(item));
    // Every star pays only once: one more than there are is never enough.
    let stars = save.available_stars();
    assert!(!crate::cosmetics::Wardrobe::default().equip(item, item.cost() - 1));
    assert!(save.equip(item));
    assert_eq!(save.available_stars(), stars - item.cost());
    save.reward_adventure(milestone + 1);
    assert_eq!(save.available_stars(), stars - item.cost() + 2);
}

/// Writes developed settlements for visual checks:
/// `NILILANE_SHOWCASE_DIR=/tmp/x cargo test --release showcase -- --ignored`
#[test]
#[ignore]
fn showcase_settlements_for_visual_review() {
    let Some(dir) = std::env::var_os("NILILANE_SHOWCASE_DIR") else {
        return;
    };
    let mut book = Book::default();
    let picks: Vec<usize> = std::env::var("NILILANE_SHOWCASE_ISLANDS")
        .ok()
        .map(|list| list.split(',').filter_map(|i| i.parse().ok()).collect())
        .unwrap_or_else(|| vec![5]);
    for &index in &picks {
        let mut run = Expedition::start(index);
        let level = run.terrain.level;
        if level.stage >= 1 {
            run.build(Build::Harbor(crate::model::Kind::Storehouse), None);
        }
        for goal in level.goals() {
            if goal.kind == Build::Monument {
                continue;
            }
            while run.island.progress(goal) < goal.count {
                let slot = run
                    .island
                    .lots
                    .iter()
                    .position(|p| p.is_some_and(|p| p.kind == goal.kind && p.tier < goal.tier));
                // Blueprint goals stay open here: the fixture never runs their quest.
                let tier = slot
                    .and_then(|lot| run.island.lots[lot])
                    .map_or(1, |p| p.tier + 1);
                if run.island.locked(level, goal.kind, tier) {
                    break;
                }
                run.build(goal.kind, slot);
            }
        }
        run.island.position = (terrain::HALL_DOOR + Vec2::new(1.5, 2.5)).to_array();
        if let Some(phase) = std::env::var("NILILANE_SHOWCASE_PHASE")
            .ok()
            .and_then(|phase| phase.parse().ok())
        {
            run.island.phase = phase;
        }
        if std::env::var_os("NILILANE_SHOWCASE_COAST").is_some() {
            let direction = Vec2::new(0.6, 0.8);
            let edge = run.terrain.shore(direction) + 1.0;
            let spot = direction * (edge - 5.0);
            if run.terrain.walkable(spot, &run.island.lots) {
                run.island.position = spot.to_array();
            }
        }
        for earlier in 0..index {
            if book.islands[earlier].is_none() {
                let mut done = Island::new(Level::at(earlier));
                done.completed = true;
                book.islands[earlier] = Some(done);
            }
        }
        book.islands[index] = Some(run.island);
        book.last = Some(index);
    }
    std::fs::create_dir_all(&dir).unwrap();
    let path = std::path::Path::new(&dir).join("nililane-abenteuer-v1.json");
    std::fs::write(path, serde_json::to_string(&book).unwrap()).unwrap();
}

#[test]
fn island_layouts_turn_their_districts_and_hills_and_keep_one_near_and_one_far() {
    use std::f32::consts::TAU;
    let sector = |at: Vec2| ((at.to_angle() / TAU * 6.0).round() as i32).rem_euclid(6);
    let mut wood = std::collections::HashSet::new();
    let mut relic = std::collections::HashSet::new();
    for index in 0..LEVELS {
        let map = Terrain::new(Level::at(index));
        wood.insert(sector(map.zone(Good::Wood).center));
        relic.insert(sector(map.relic));
        let reach: Vec<f32> = Good::RAW
            .into_iter()
            .map(|good| map.zone(good).center.length() / map.radius)
            .collect();
        let near = reach.iter().copied().fold(f32::MAX, f32::min);
        assert!(
            near < 0.6,
            "{}: kein nahes Gebiet {reach:?}",
            map.level.name
        );
        assert!(
            Good::RAW.into_iter().any(|good| {
                let center = map.zone(good).center;
                center.length() >= map.radius_at(center.to_angle()) * 0.74
            }),
            "{}: kein fernes Gebiet",
            map.level.name
        );
        if map.level.stage == 0 {
            assert!(reach[0] < 0.6, "{}: Holz liegt zu weit weg", map.level.name);
        }
    }
    assert!(wood.len() >= 5, "Holz liegt fast immer gleich: {wood:?}");
    assert!(
        relic.len() >= 4,
        "Die Gipfel liegen fast immer gleich: {relic:?}"
    );
}

#[test]
fn a_saved_island_keeps_its_node_counts_and_frees_anyone_standing_in_a_node() {
    let index = CORE_HARBORS * 2 + 5;
    let level = Level::at(index);
    let map = Terrain::new(level);
    let mut island = Island::new(level);
    island.lots[0] = Some(Property {
        kind: Build::Harbor(level.home()),
        tier: 3,
    });
    island.prepare_logistics(&map);
    let stone = (0..map.deposits.len())
        .find(|&id| map.deposits[id].kind == Good::Stone)
        .unwrap();
    island.remaining[stone] = 3;
    assert!(island.assign(Task::Gather(stone), &map));
    // As if the nodes had moved since the save: Nili and the gatherer stand inside one.
    island.position = map.deposits[stone].at.to_array();
    island.hauls[0].position = map.deposits[stone + 1].at.to_array();
    let mut book = Book::default();
    book.islands[index] = Some(island);
    let (mut book, damaged) = Book::parse(&serde_json::to_vec(&book).unwrap());
    assert!(!damaged);
    let island = book.islands[index].as_mut().unwrap();
    assert_eq!(island.remaining.len(), map.deposits.len());
    assert_eq!(island.remaining[stone], 3);
    assert_eq!(island.workers, [Task::Gather(stone)]);
    let nili = Vec2::from_array(island.position);
    assert!(map.walkable(nili, &island.lots));
    assert!(nili.distance(map.deposits[stone].at) < 2.0);
    assert!(map.walkable(Vec2::from_array(island.hauls[0].position), &island.lots));
    for _ in 0..1500 {
        island.tick_hauling(&map, 0.1);
    }
    assert_eq!(island.remaining[stone], 0);
    assert!(island.amount(Good::Stone) >= 3);
}

#[test]
fn island_twists_vary_skip_first_islands_and_do_what_they_promise() {
    use super::twists::{BUSY_HANDS, FAIR_WIND};
    let mut seen = std::collections::HashSet::new();
    for index in 0..LEVELS {
        let level = Level::at(index);
        let map = Terrain::new(level);
        let twist = level.twist();
        assert_eq!(twist.is_none(), level.stage == 0, "{}", level.name);
        let rich: Vec<_> = map.deposits.iter().filter(|d| d.rich()).collect();
        let Some(twist) = twist else {
            assert!(map.deposits.iter().all(|d| d.extra == 0));
            continue;
        };
        seen.insert(twist);
        assert!(!twist.line(level.region).is_empty() && !twist.name().is_empty());
        if level.stage > 1 {
            assert_ne!(Level::at(index - 1).twist(), Some(twist), "{}", level.name);
        }
        assert_eq!(
            rich.len(),
            usize::from(twist == Twist::OreVein),
            "{}",
            level.name
        );
        match twist {
            Twist::RichWoods => {
                let trees = map.deposits.iter().filter(|d| d.kind == Good::Wood).count();
                assert!(trees * 10 >= (24 + level.stage * 4) * 12, "{}", level.name);
            }
            Twist::OreVein => assert_eq!(rich[0].kind, Good::Ore),
            Twist::FertileSoil => assert!(
                map.deposits
                    .iter()
                    .filter(|d| d.kind == Good::Food)
                    .all(|d| d.units() > d.base_units())
            ),
            Twist::FairWind => {
                let offer = level.export(Export::Regular).unwrap();
                assert!((offer.seconds - 21.0 * FAIR_WIND).abs() < 1e-3);
            }
            Twist::FestiveMood => {
                let festival = (0..6)
                    .filter_map(|round| level.encounter_in(0, round))
                    .find(|spec| spec.event == Event::Festival)
                    .unwrap();
                let usual = 5 + level.stage as u16 / 3;
                assert_eq!(festival.reward.1, usual + usual.div_ceil(2));
            }
            Twist::BusyHands => {
                let mut island = Island::new(level);
                island.lots[0] = Some(Property {
                    kind: Build::Sawmill,
                    tier: 1,
                });
                island.add(Good::Wood, 2);
                island.add(Good::Food, 1);
                assert!(island.start_production(&map, 0));
                let usual = Build::Sawmill.recipe(1, level.region).unwrap().seconds;
                let duration = island.batch(0).unwrap().duration;
                assert!((duration - usual / BUSY_HANDS).abs() < 1e-3);
            }
        }
    }
    assert_eq!(seen.len(), Twist::ALL.len(), "{seen:?}");
}

#[test]
fn the_harbor_market_sells_a_load_that_nili_carries_to_a_site_and_the_hall() {
    let mut a = Adventure {
        book: Book::default(),
        ..Adventure::default()
    };
    a.open(CORE_HARBORS * 3 + 8, true);
    a.screen = Screen::Walk;
    let map = a.terrain.clone().unwrap();
    let level = map.level;
    let mut game = Game::default();
    let mut campaign = Campaign::default();
    let bricks = level.shop()[0];
    assert_eq!(bricks.good, Good::Bricks);
    let island = a.active_mut().unwrap();
    island.market.marks = bricks.marks + 1;
    assert!(island.plan_build(level, 1, Build::Forge));
    let missing = island.site(1).unwrap().missing(Good::Bricks);
    assert!(missing > 0 && missing < bricks.units);
    act(Command::Buy(0), &mut a, &mut game, &mut campaign);
    assert!(a.active().unwrap().cargo.is_none(), "nur am Handelshafen");

    a.active_mut().unwrap().position = map.trade_pier.to_array();
    act(Command::Buy(0), &mut a, &mut game, &mut campaign);
    let island = a.active().unwrap();
    assert_eq!(island.market.marks, 1);
    assert_eq!(island.cargo.map(|load| load.kind), Some(Good::Bricks));
    assert_eq!(island.cargo.unwrap().units, bricks.units);
    assert_eq!(a.waypoint, Some(Target::Plot(1)));
    act(Command::Buy(1), &mut a, &mut game, &mut campaign);
    assert_eq!(a.active().unwrap().market.marks, 1, "zu wenig Marken");

    a.active_mut().unwrap().position = (map.plots[1] + Vec2::new(0.0, 2.3)).to_array();
    act(
        Command::Use(Target::Plot(1)),
        &mut a,
        &mut game,
        &mut campaign,
    );
    let island = a.active().unwrap();
    assert_eq!(island.site(1).unwrap().missing(Good::Bricks), 0);
    assert_eq!(island.cargo.unwrap().units, bricks.units - missing);
    a.active_mut().unwrap().position = terrain::HALL_DOOR.to_array();
    act(Command::Use(Target::Hall), &mut a, &mut game, &mut campaign);
    let island = a.active().unwrap();
    assert_eq!(island.amount(Good::Bricks), bricks.units - missing);
    assert!(island.cargo.is_none());

    // No region buys back what it ships out.
    for region in Region::ALL {
        let level = Level::at(region as usize * CORE_HARBORS + 9);
        let shipped = Export::ALL.map(|quality| level.export(quality).unwrap().good);
        for offer in level.shop() {
            assert!(!shipped.contains(&offer.good), "{:?}", offer.good);
        }
    }
}

#[test]
fn a_landmark_speeds_up_workshops_within_fourteen_steps() {
    let level = Level::at(CORE_HARBORS + 9);
    let map = Terrain::new(level);
    let mut island = Island::new(level);
    island.lots[0] = Some(Property {
        kind: Build::Monument,
        tier: 2,
    });
    let near = (1..map.plots.len())
        .find(|&lot| map.plots[lot].distance(map.plots[0]) <= LANDMARK_REACH)
        .unwrap();
    let far = (1..map.plots.len())
        .find(|&lot| map.plots[lot].distance(map.plots[0]) > LANDMARK_REACH)
        .unwrap();
    assert!((island.monument_bonus(&map, near) - 0.2).abs() < 1e-5);
    assert_eq!(island.monument_bonus(&map, far), 0.0);
}

#[test]
fn the_last_goal_plays_a_fanfare_and_the_summary_opens_after_a_beat() {
    let mut a = Adventure {
        book: Book::default(),
        ..Adventure::default()
    };
    a.open(0, true);
    a.screen = Screen::Walk;
    let level = a.terrain.as_ref().unwrap().level;
    let mut game = Game::default();
    let mut save = Campaign::default();
    let island = a.active_mut().unwrap();
    for (lot, goal) in level.goals().enumerate() {
        assert_eq!(goal.count, 1);
        island.lots[lot] = Some(Property {
            kind: goal.kind,
            tier: goal.tier,
        });
    }
    let (stock, count) = level.reserve();
    island.add(stock, count);
    island.pearls = 1;
    check_victory(&mut a, &mut game, &mut save);
    assert!(a.active().unwrap().completed);
    assert_eq!(a.screen, Screen::Walk);
    assert_eq!(game.note, "Insel abgeschlossen");
    for _ in 0..8 {
        process_work(&mut a, &mut game, &mut save, 0.18);
    }
    assert_eq!(a.screen, Screen::Walk, "zu früh");
    for _ in 0..3 {
        process_work(&mut a, &mut game, &mut save, 0.18);
    }
    assert_eq!(a.screen, Screen::Finish);
    assert_eq!(a.finale, None);
    act(Command::Close, &mut a, &mut game, &mut save);
    for _ in 0..12 {
        process_work(&mut a, &mut game, &mut save, 0.18);
    }
    assert_eq!(a.screen, Screen::Walk, "nur einmal");

    // Opening the summary during the beat ends it.
    a.finale = Some(1.0);
    act(Command::Summary, &mut a, &mut game, &mut save);
    act(Command::Close, &mut a, &mut game, &mut save);
    for _ in 0..12 {
        process_work(&mut a, &mut game, &mut save, 0.18);
    }
    assert_eq!(a.screen, Screen::Walk);
}

/// Puts every building goal of `level` on the island at once.
fn meet_building_goals(island: &mut Island, level: Level) {
    for goal in level.goals() {
        for _ in island.progress(goal)..goal.count {
            let free = (0..island.lots.len())
                .find(|&lot| island.lots[lot].is_none() && goal.kind.fits(level, lot))
                .unwrap();
            island.lots[free] = Some(Property {
                kind: goal.kind,
                tier: goal.tier,
            });
        }
    }
}

#[test]
fn first_islands_stay_simple_and_later_ones_mix_one_stock_goal_with_richer_goals() {
    let mut mix = std::collections::BTreeMap::new();
    for index in 0..LEVELS {
        let level = Level::at(index);
        let island = Island::new(level);
        let rows = level.objectives();
        let challenges = level.challenges();
        for &row in &rows {
            *mix.entry(row.family()).or_insert(0) += 1;
            let hint = row.hint(level, &island);
            assert!(!row.title(level).is_empty(), "{}: {row:?}", level.name);
            assert!(
                hint.ends_with(['.', '!']) && hint.chars().count() <= 100,
                "{}: {hint}",
                level.name
            );
            assert!(!island.reached(level, row), "{}: {row:?}", level.name);
        }
        let stock = rows
            .iter()
            .filter(|row| matches!(row, Objective::Stock(..)))
            .count();
        assert_eq!(stock, 1, "{}", level.name);
        if level.stage == 0 {
            // One pearl from the sea, everything else is plain.
            assert_eq!(challenges, [Challenge::Pearls(1)], "{}", level.name);
            assert_eq!(rows.iter().filter(|row| !row.plain()).count(), 1);
            continue;
        }
        assert!(
            (2..=5).contains(&challenges.len()),
            "{}: {challenges:?}",
            level.name
        );
        let families: Vec<_> = challenges
            .iter()
            .map(|&challenge| Objective::Challenge(challenge).family())
            .collect();
        for (i, family) in families.iter().enumerate() {
            assert!(
                !families[..i].contains(family),
                "{}: {families:?}",
                level.name
            );
        }
        // Every twist comes with a goal that uses it.
        let twist = match level.twist().unwrap() {
            Twist::RichWoods | Twist::FertileSoil => "Ernte",
            Twist::OreVein => "Erzader",
            Twist::BusyHands => "Gleichzeitig",
            Twist::FestiveMood => "Ereignis",
            Twist::FairWind => "Handel",
        };
        assert!(families.contains(&twist), "{}: {families:?}", level.name);
    }
    println!("Zielmix: {mix:?}");
    for family in [
        "Bürger",
        "Gleichzeitig",
        "Warenkette",
        "Besuch",
        "Ereignis",
        "Handel",
        "Erzader",
        "Ernte",
        "Perlen",
        "Tor",
    ] {
        assert!(
            mix.get(family).is_some_and(|&n| n >= 4),
            "{family}: {mix:?}"
        );
    }
}

#[test]
fn citizens_move_in_with_new_homes_and_upgrades_and_the_advice_offers_both() {
    let index = 3;
    let level = Level::at(index);
    let citizens = Challenge::Citizens(5);
    assert_eq!(level.challenges()[0], citizens);
    let goal = Objective::Challenge(citizens);
    let mut a = Adventure {
        book: Book::default(),
        ..Adventure::default()
    };
    a.open(index, true);
    meet_building_goals(a.active_mut().unwrap(), level);
    assert_eq!(a.active().unwrap().progress_of(level, goal).figure(), "2/5");
    let advice = a.advice().unwrap();
    assert!(advice.text.starts_with("Mehr Bürger"), "{advice:?}");
    let Some(Target::Plot(lot)) = advice.target else {
        panic!("{advice:?}");
    };
    let island = a.active_mut().unwrap();
    assert!(island.lots[lot].is_none());
    island.lots[lot] = Some(Property {
        kind: Build::Harbor(level.home()),
        tier: 1,
    });
    assert_eq!(island.progress_of(level, goal).figure(), "4/5");
    let advice = a.advice().unwrap();
    assert!(advice.text.contains("Stufe 2"), "{advice:?}");
    let Some(Target::Plot(home)) = advice.target else {
        panic!("{advice:?}");
    };
    a.active_mut().unwrap().lots[home].as_mut().unwrap().tier = 2;
    assert!(a.active().unwrap().reached(level, goal));
}

#[test]
fn only_different_workshops_working_at_the_same_moment_count_together() {
    let level = Level::at(2);
    let together = Challenge::Busy(2);
    assert!(level.challenges().contains(&together));
    let goal = Objective::Challenge(together);
    let map = Terrain::new(level);
    let mut island = Island::new(level);
    for (lot, kind) in [
        Build::Harbor(level.home()),
        Build::Sawmill,
        Build::Sawmill,
        Build::Brickyard,
        Build::Harbor(level.well()),
    ]
    .into_iter()
    .enumerate()
    {
        island.lots[lot] = Some(Property { kind, tier: 1 });
    }
    for (good, units) in [
        (Good::Wood, 9),
        (Good::Food, 2),
        (Good::Clay, 3),
        (Good::Water, 1),
    ] {
        island.add(good, units);
    }
    // The well needs nothing, and two sawmills are one kind of workshop.
    assert!(island.start_production(&map, 4));
    assert!(island.start_production(&map, 1));
    assert!(island.start_production(&map, 2));
    assert_eq!(island.tally.busy, 1);
    island.tick_production(&map, 60.0);
    // One after the other does not count.
    assert!(island.start_production(&map, 3));
    assert_eq!(island.tally.busy, 1);
    assert!(!island.reached(level, goal));
    island.add(Good::Wood, 2);
    island.add(Good::Food, 1);
    assert!(island.start_production(&map, 1));
    assert_eq!(island.tally.busy, 2);
    let saved: Island = serde_json::from_slice(&serde_json::to_vec(&island).unwrap()).unwrap();
    assert!(saved.reached(level, goal));
}

#[test]
fn the_goods_chain_counts_what_workshops_make_even_when_it_is_used_up() {
    let level = Level::at(5);
    let chain = Challenge::Chain([Good::Boards, Good::Tools, Good::Meals], 5);
    assert!(level.challenges().contains(&chain));
    let goal = Objective::Challenge(chain);
    let map = Terrain::new(level);
    let mut island = Island::new(level);
    island.lots[0] = Some(Property {
        kind: Build::Sawmill,
        tier: 1,
    });
    for _ in 0..2 {
        island.add(Good::Wood, 2);
        island.add(Good::Food, 1);
        assert!(island.start_production(&map, 0));
        island.tick_production(&map, 20.0);
    }
    assert_eq!(island.tally.made[Good::Boards as usize], 8);
    // Boards used on a site still count for the chain.
    island.stores[Good::Boards as usize] = 0;
    assert_eq!(island.progress_of(level, goal).figure(), "1/3");
    let hint = goal.hint(level, &island);
    assert!(
        hint.contains("Werkzeug 0/5") && !hint.contains("Bretter"),
        "{hint}"
    );
    assert_eq!(goal.icon(level, &island), Good::Tools.icon(level.region));
}

#[test]
fn helped_visitors_count_and_a_missed_event_comes_back_for_its_goal() {
    let level = Level::at(2);
    let fire = Challenge::Event(Event::Fire);
    assert!(level.challenges().contains(&fire));
    let goal = Objective::Challenge(fire);
    let mut island = Island::new(level);
    island.lots[0] = Some(Property {
        kind: Build::Harbor(level.home()),
        tier: 1,
    });
    assert_eq!(island.update_encounters(level, 60.0).offered, [0]);
    assert_eq!(island.encounter(level, 0).unwrap().event, Event::Fire);
    // Nobody comes and the fire goes out on its own: no help, no goal.
    assert_eq!(island.update_encounters(level, 151.0).burned_out, [0]);
    assert_eq!(island.tally.helped, 0);
    assert!(!island.reached(level, goal));
    // The next visitor brings something else, the one after that the fire again.
    assert_eq!(island.update_encounters(level, 241.0).offered, [0]);
    let other = island.encounter(level, 0).unwrap().event;
    assert_ne!(other, Event::Fire);
    island.encounters.changed(0, EncounterStatus::Working);
    assert_eq!(island.update_encounters(level, 10.0).finished, [0]);
    assert_eq!(island.tally.helped, 1);
    assert!(island.tally.solved(other) && !island.reached(level, goal));
    assert_eq!(island.update_encounters(level, 241.0).offered, [0]);
    assert_eq!(island.encounter(level, 0).unwrap().event, Event::Fire);
    island.encounters.changed(0, EncounterStatus::Working);
    assert_eq!(island.update_encounters(level, 10.0).finished, [0]);
    assert!(island.reached(level, goal));
    let visitors = Objective::Challenge(Challenge::Visitors(2));
    assert_eq!(island.progress_of(level, visitors).figure(), "2/2");
    let saved: Island = serde_json::from_slice(&serde_json::to_vec(&island).unwrap()).unwrap();
    assert_eq!(saved.tally, island.tally);
}

#[test]
fn a_festival_goal_asks_to_help_the_visitor_who_is_here_and_the_festival_follows() {
    let mut a = Adventure {
        book: Book::default(),
        ..Adventure::default()
    };
    a.open(3, true);
    let level = a.terrain.as_ref().unwrap().level;
    let festival = Objective::Challenge(Challenge::Event(Event::Festival));
    assert!(level.objectives().contains(&festival));
    let island = a.active_mut().unwrap();
    meet_building_goals(island, level);
    let home = island.smallest_home(level).unwrap();
    island.lots[home].as_mut().unwrap().tier = 4;
    assert_eq!(island.update_encounters(level, 60.0).offered, [0]);
    assert_ne!(island.encounter(level, 0).unwrap().event, Event::Festival);
    assert!(festival.hint(level, island).starts_with("Hilf erst"));
    let advice = a.advice().unwrap();
    assert_eq!(advice.target, Some(Target::Encounter(0)), "{advice:?}");
    let island = a.active_mut().unwrap();
    island.encounters.changed(0, EncounterStatus::Working);
    assert_eq!(island.update_encounters(level, 10.0).finished, [0]);
    assert!(island.update_encounters(level, 241.0).offered.contains(&0));
    assert_eq!(island.encounter(level, 0).unwrap().event, Event::Festival);
    assert_eq!(festival.hint(level, island), Event::Festival.how());
}

#[test]
fn ore_from_the_golden_vein_and_gathered_food_count_for_their_goals() {
    let level = Level::at(4);
    assert_eq!(level.twist(), Some(Twist::OreVein));
    let vein = Objective::Challenge(Challenge::Vein(26));
    assert!(level.objectives().contains(&vein));
    let map = Terrain::new(level);
    let mut island = Island::new(level);
    island.prepare_logistics(&map);
    let rich = map.deposits.iter().position(|d| d.rich()).unwrap();
    let plain = (0..map.deposits.len())
        .find(|&id| map.deposits[id].kind == Good::Ore && id != rich)
        .unwrap();
    let load = island.carry_resource(&map, plain).unwrap().units;
    assert_eq!(island.tally.vein, 0);
    assert_eq!(island.tally.gathered[Good::Ore as usize], load);
    island.cargo = None;
    let load = island.carry_resource(&map, rich).unwrap().units;
    assert_eq!(island.tally.vein, load);
    assert_eq!(
        island.progress_of(level, vein).figure(),
        format!("{load}/26")
    );

    // Citizens who gather count as well.
    let mut run = Expedition::start(6);
    let level = run.terrain.level;
    assert_eq!(level.twist(), Some(Twist::FertileSoil));
    let harvest = Objective::Challenge(Challenge::Harvest(Good::Food, 44));
    assert!(level.objectives().contains(&harvest));
    run.build(Build::Harbor(level.home()), None);
    let field = run
        .island
        .available_near(&run.terrain, Good::Food, terrain::HALL_DOOR)
        .unwrap();
    assert_eq!(run.island.tally.gathered[Good::Food as usize], 0);
    assert!(run.island.assign(Task::Gather(field), &run.terrain));
    for _ in 0..1600 {
        run.island.tick_hauling(&run.terrain, 0.1);
        if run.island.hauls[0].cargo.is_some() {
            break;
        }
    }
    let carried = run.island.hauls[0].cargo.unwrap().units;
    assert_eq!(run.island.tally.gathered[Good::Food as usize], carried);
    assert_eq!(
        run.island.progress_of(level, harvest).figure(),
        format!("{carried}/44")
    );
}

#[test]
fn trade_crossings_count_for_the_harbor_goal_named_after_the_neighbour() {
    let level = Level::at(7);
    assert_eq!(level.twist(), Some(Twist::FairWind));
    let goal = Objective::Challenge(Challenge::Crossings(3));
    assert!(level.objectives().contains(&goal));
    assert_eq!(goal.title(level), "Handelsfahrten nach Paros");
    let mut island = Island::new(level);
    let offer = level.export(Export::Regular).unwrap();
    island.add(offer.good, offer.units);
    assert!(island.pack_export(level, Export::Regular));
    assert!(island.launch_export(level));
    assert_eq!(
        island.tick_export(level, offer.seconds + 0.1),
        Some(offer.marks)
    );
    assert_eq!(island.progress_of(level, goal).figure(), "1/3");
    assert!(goal.hint(level, &island).contains("Handelshafen"));
}

#[test]
fn older_saves_load_with_empty_goal_counts() {
    let level = Level::at(5);
    let mut island = Island::new(level);
    island.tally.made[Good::Boards as usize] = 4;
    let mut value = serde_json::to_value(&island).unwrap();
    value.as_object_mut().unwrap().remove("tally");
    let old: Island = serde_json::from_value(value.clone()).unwrap();
    assert_eq!(old.tally, goals::Tally::default());
    assert!(!old.victory(level));
    // A tally saved with fewer goods or fields keeps what it has.
    value["tally"] = serde_json::json!({ "made": [0, 0, 0, 0, 0, 0, 7] });
    let partial: Island = serde_json::from_value(value).unwrap();
    assert_eq!(partial.tally.made[Good::Boards as usize], 7);
    assert_eq!(partial.tally.busy, 0);
}

#[test]
fn advice_leads_to_busy_workshops_urgent_visitors_the_golden_vein_and_explains_waiting() {
    let mut a = Adventure {
        book: Book::default(),
        ..Adventure::default()
    };
    a.open(2, true);
    let level = a.terrain.as_ref().unwrap().level;
    meet_building_goals(a.active_mut().unwrap(), level);
    // Two workshops at once: the first one still needs a citizen.
    let advice = a.advice().unwrap();
    let Some(Target::Plot(lot)) = advice.target else {
        panic!("{advice:?}");
    };
    assert!(advice.text.contains("braucht einen Bürger"), "{advice:?}");
    let shop = a.active().unwrap().lots[lot].unwrap().kind;
    assert!(
        shop.recipe(1, level.region)
            .is_some_and(|recipe| !recipe.need.is_empty())
    );

    // With all else done and no visitor yet, the line explains the open goal.
    let island = a.active_mut().unwrap();
    island.tally.busy = 2;
    island.orders_delivered = level.order_count();
    let (stock, count) = level.reserve();
    island.add(stock, count);
    // Diving gives something to do in the meantime.
    let advice = a.advice().unwrap();
    assert!(matches!(advice.target, Some(Target::Reef(_))), "{advice:?}");
    a.active_mut().unwrap().pearls = 0b11;
    let advice = a.advice().unwrap();
    assert_eq!(advice.target, None, "{advice:?}");
    assert_eq!(advice.text, Event::Fire.how());

    // The fire for the island goal comes before anything else.
    a.active_mut().unwrap().update_encounters(level, 60.0);
    let advice = a.advice().unwrap();
    assert_eq!(advice.target, Some(Target::Encounter(0)), "{advice:?}");
    assert!(advice.text.contains("Myrto"), "{}", advice.text);
    a.active_mut()
        .unwrap()
        .encounters
        .changed(0, EncounterStatus::Seeking);
    let advice = a.advice().unwrap();
    assert_eq!(
        advice.target,
        Some(Target::EncounterSource(0)),
        "{advice:?}"
    );
    assert!(a.target_position(Target::EncounterSource(0)).is_some());

    // On an ore island the golden vein is next once enough citizens live there.
    a.open(4, true);
    let level = a.terrain.as_ref().unwrap().level;
    let island = a.active_mut().unwrap();
    meet_building_goals(island, level);
    let home = island.smallest_home(level).unwrap();
    island.lots[home].as_mut().unwrap().tier = 4;
    let advice = a.advice().unwrap();
    let Some(Target::Deposit(id)) = advice.target else {
        panic!("{advice:?}");
    };
    assert!(
        a.terrain.as_ref().unwrap().deposits[id].rich(),
        "{advice:?}"
    );
    assert!(
        a.active()
            .unwrap()
            .watched_goods(level)
            .contains(&Good::Ore)
    );
}

#[test]
fn every_island_hides_reachable_treasure_chests() {
    for index in 0..LEVELS {
        let map = Terrain::new(Level::at(index));
        let name = map.level.name;
        assert!(
            (3..=8).contains(&map.chests.len()),
            "{name}: {}",
            map.chests.len()
        );
        for &at in &map.chests {
            assert!(map.walkable(at, &[]), "{name}: {at}");
            assert!(
                map.route(terrain::HALL_DOOR, at, 1.2, &[]).is_some(),
                "{name}: {at} ist nicht erreichbar"
            );
        }
        let again = Terrain::new(Level::at(index));
        assert_eq!(map.chests, again.chests);
    }
}

#[test]
fn a_chest_pays_once_and_the_last_one_adds_a_reward() {
    let mut a = Adventure::default();
    a.open(0, true);
    a.screen = Screen::Walk;
    let mut game = Game::default();
    game.view = View::Adventure;
    let map = a.terrain.clone().unwrap();
    let total = |a: &Adventure| -> u32 {
        a.active()
            .unwrap()
            .stores
            .iter()
            .map(|&n| u32::from(n))
            .sum()
    };
    open_chests(&mut a, &mut game);
    assert_eq!(a.treasure(), (0, map.chests.len()));
    let mut last = 0;
    for (n, &at) in map.chests.iter().enumerate() {
        a.active_mut().unwrap().position = at.to_array();
        let before = total(&a);
        open_chests(&mut a, &mut game);
        last = total(&a) - before;
        assert!(last > 0);
        open_chests(&mut a, &mut game);
        assert_eq!(total(&a), before + last, "paid twice");
        assert_eq!(a.treasure().0, n as u32 + 1);
    }
    let plain: u16 = treasure(map.level, map.chests.len() - 1)
        .iter()
        .map(|g| g.1)
        .sum();
    assert!(last > u32::from(plain));
    // Islands saved before the chests existed start with all of them closed.
    let mut saved = serde_json::to_value(a.active().unwrap()).unwrap();
    saved.as_object_mut().unwrap().remove("chests");
    let island: Island = serde_json::from_value(saved).unwrap();
    assert_eq!(island.chests, 0);
}

#[test]
fn a_golden_blow_ends_the_work_early_and_pays_extra() {
    let mut a = Adventure::default();
    a.open(0, true);
    a.active_mut().unwrap().stores.fill(0);
    a.screen = Screen::Walk;
    let mut game = Game::default();
    game.view = View::Adventure;
    let mut save = Campaign::default();
    let target = Target::Deposit(0);
    let at = a.target_position(target).unwrap() + Vec2::X;
    a.active_mut().unwrap().position = at.to_array();
    act(Command::Use(target), &mut a, &mut game, &mut save);
    // Too early: nothing is lost but the rhythm, and there is no second try.
    act(Command::Strike, &mut a, &mut game, &mut save);
    assert_eq!(a.harvesting.unwrap().strike, Strike::Missed);
    while a.harvesting.unwrap().progress() <= a.harvesting.unwrap().gold {
        process_work(&mut a, &mut game, &mut save, 0.05);
    }
    act(Command::Strike, &mut a, &mut game, &mut save);
    assert_eq!(a.harvesting.unwrap().strike, Strike::Missed);
    a.harvesting = None;
    a.active_mut().unwrap().cargo = None;
    act(Command::Use(target), &mut a, &mut game, &mut save);
    while !a.harvesting.unwrap().golden() {
        process_work(&mut a, &mut game, &mut save, 0.05);
    }
    act(Command::Strike, &mut a, &mut game, &mut save);
    assert_eq!(a.rhythm, 1);
    process_work(&mut a, &mut game, &mut save, 0.1);
    let island = a.active().unwrap();
    assert!(island.cargo.unwrap().units > 0);
    assert_eq!(island.amount(Good::Wood), golden_bonus(1));
    // A steady rhythm shortens the work and raises the bonus.
    let slow = Harvest::new(Good::Wood, 0, 0, 1);
    let quick = Harvest::new(Good::Wood, 0, 5, 1);
    assert!(quick.duration < slow.duration);
    assert!(golden_bonus(6) > golden_bonus(1));
    for kind in Good::RAW {
        for seed in 0..40 {
            let work = Harvest::new(kind, 0, 9, seed);
            assert!(work.gold - work.margin() > 0.15 && work.gold + work.margin() < 1.0);
            assert!(2.0 * work.margin() * work.duration >= 0.4);
        }
    }
}

#[test]
fn every_island_buries_three_treasures_and_the_last_one_fills_the_album() {
    let mut save = Campaign::default();
    for index in 0..LEVELS {
        let map = Terrain::new(Level::at(index));
        assert_eq!(map.buried.len(), BURIED, "island {index}");
        for &at in &map.buried {
            assert!(
                map.shore(at) > 2.0 && map.height(at) < 3.6,
                "island {index}"
            );
        }
    }
    let (mut a, mut game) = (Adventure::default(), Game::default());
    let level = Level::at(4);
    let map = Terrain::new(level);
    a.book.islands[4] = Some(Island::new(level));
    a.book.last = Some(4);
    a.selected = 4;
    a.terrain = Some(map.clone());
    for (id, at) in map.buried.iter().enumerate() {
        a.active_mut().unwrap().position = at.to_array();
        assert!(a.scent().unwrap() > 0.98);
        dig(&mut a, &mut game, &mut save, id);
        // The same hole pays only once.
        let stores = a.active().unwrap().stores;
        dig(&mut a, &mut game, &mut save, id);
        assert_eq!(stores, a.active().unwrap().stores);
        assert_eq!(save.album.finds(), u32::from(id + 1 == BURIED));
    }
    assert_eq!(a.scent(), None);
}

#[test]
fn golden_hammer_blows_save_building_time_but_never_finish_a_house() {
    let level = Level::at(0);
    let mut island = Island::new(level);
    let lot = (0..island.lots.len())
        .find(|&lot| island.plan_build(level, lot, Build::Harbor(crate::model::Kind::House)))
        .unwrap();
    assert!(!island.hammer(lot, 2.0));
    let site = island.construction[lot].as_mut().unwrap();
    site.materials = site.needed;
    assert!(island.hammer(lot, 2.0));
    assert!((island.site(lot).unwrap().work - 2.0).abs() < 0.001);
    for _ in 0..40 {
        island.hammer(lot, 2.0);
    }
    assert!(island.site(lot).unwrap().progress() < 1.0);
}

#[test]
fn summit_and_bottle_can_be_reached_and_pay_once() {
    for index in 0..LEVELS {
        let level = Level::at(index);
        let map = Terrain::new(level);
        let lots = vec![None; map.plots.len()];
        for at in [map.lookout, map.bottle] {
            assert!(
                map.free_spot(at, &lots).distance(at) < 1.2,
                "island {index}: {at}"
            );
        }
        assert!(map.walkable(terrain::HALL_DOOR, &lots));
    }
    let (mut a, mut game) = (Adventure::default(), Game::default());
    let level = Level::at(3);
    let map = Terrain::new(level);
    a.book.islands[3] = Some(Island::new(level));
    a.book.last = Some(3);
    a.terrain = Some(map.clone());
    a.active_mut().unwrap().position = map.bottle.to_array();
    find_secrets(&mut a, &mut game);
    assert!(a.active().unwrap().bottle);
    assert!(matches!(a.waypoint, Some(Target::Dig(_))));
    a.active_mut().unwrap().position = map.lookout.to_array();
    find_secrets(&mut a, &mut game);
    let stores = a.active().unwrap().stores;
    assert!(a.active().unwrap().lookout && a.vista > 0.0);
    find_secrets(&mut a, &mut game);
    assert_eq!(stores, a.active().unwrap().stores);
}

#[test]
fn a_load_can_be_put_down_and_taken_up_again() {
    let level = Level::at(0);
    let (mut a, mut game, mut save) = (Adventure::default(), Game::default(), Campaign::default());
    a.book.islands[0] = Some(Island::new(level));
    a.book.last = Some(0);
    a.terrain = Some(Terrain::new(level));
    a.active_mut().unwrap().cargo = Some(super::logistics::Cargo {
        kind: Good::Wood,
        units: 3,
    });
    act(Command::PutDown, &mut a, &mut game, &mut save);
    let island = a.active().unwrap();
    assert!(island.cargo.is_none());
    assert_eq!(island.dropped_load(0).unwrap().cargo.units, 3);
    act(
        Command::Use(Target::Dropped(0)),
        &mut a,
        &mut game,
        &mut save,
    );
    assert_eq!(a.active().unwrap().cargo.unwrap().units, 3);
}

#[test]
fn a_fresh_island_brings_material_for_a_first_building() {
    for index in 0..LEVELS {
        let mut adventure = Adventure::default();
        adventure.open(index, true);
        let island = adventure.active().unwrap();
        assert_eq!(island.amount(Good::Wood), 6);
        assert_eq!(island.amount(Good::Stone), 4);
        assert!(island.free_storage() > 0);
    }
}

/// An adventure on `index` with Nili next to `at`.
fn beside(index: usize, at: impl Fn(&Terrain) -> Vec2) -> (Adventure, Game, Campaign) {
    let mut a = Adventure {
        book: Book::default(),
        ..Adventure::default()
    };
    a.open(index, false);
    a.screen = Screen::Walk;
    let place = at(a.terrain.as_ref().unwrap());
    a.active_mut().unwrap().position = place.to_array();
    (a, Game::default(), Campaign::default())
}

#[test]
fn nili_swims_but_stays_on_the_beach_with_full_arms() {
    for index in (0..LEVELS).step_by(7) {
        let terrain = Terrain::new(Level::at(index));
        let lots = vec![None; terrain.plots.len()];
        let reef = terrain.reefs[0];
        let out = reef.normalize();
        let beach = (0..200)
            .map(|n| reef - out * n as f32 * 0.1)
            .find(|&at| terrain.accessible(at))
            .unwrap();
        let mut here = beach;
        let mut dry = beach;
        for _ in 0..200 {
            here = terrain.roam(here, out * 0.1, &lots);
            dry = terrain.walk(dry, out * 0.1, &lots);
        }
        assert!(terrain.swimmable(here) && terrain.depth(here) > 0.6);
        assert!(terrain.accessible(dry), "{}", terrain.level.name);
        // Nobody gets lost at sea.
        for _ in 0..600 {
            here = terrain.roam(here, out * 0.1, &lots);
        }
        assert!(terrain.shore(here) >= -9.0, "{}", terrain.level.name);
    }
}

#[test]
fn a_dive_brings_goods_and_one_pearl_per_reef_that_count_for_stars() {
    let (mut a, mut game, mut save) = beside(3, |map| map.reefs[1]);
    let stars = save.available_stars();
    let before = a.active().unwrap().stores;
    act(Command::Use(Target::Reef(1)), &mut a, &mut game, &mut save);
    assert!(a.dive.is_some());
    for _ in 0..400 {
        if a.dive
            .as_ref()
            .is_some_and(|dive| dive.bag.contains(&Catch::Pearl))
        {
            act(Command::Surface, &mut a, &mut game, &mut save);
        }
        process_work(&mut a, &mut game, &mut save, 0.05);
    }
    let island = a.active().unwrap();
    assert!(a.dive.is_none() && island.pearl_taken(1) && island.pearl_count() == 1);
    assert_ne!(island.stores, before);
    assert_eq!(save.feats.pearls, 1);
    // The empty reef can not be dived again.
    act(Command::Use(Target::Reef(1)), &mut a, &mut game, &mut save);
    assert!(a.dive.is_none());
    save.feats.pearls = PEARLS_PER_STAR;
    assert_eq!(save.available_stars(), stars + 1);

    // Out of breath there is no pearl, and the reef stays.
    a.active_mut().unwrap().position = a.terrain.as_ref().unwrap().reefs[2].to_array();
    act(Command::Use(Target::Reef(2)), &mut a, &mut game, &mut save);
    for _ in 0..400 {
        process_work(&mut a, &mut game, &mut save, 0.05);
    }
    assert!(a.dive.is_none() && !a.active().unwrap().pearl_taken(2));
}

#[test]
fn the_stones_tell_the_order_and_the_gate_pays_once() {
    let (mut a, mut game, mut save) = beside(1, |map| map.signs[0]);
    for step in 0..SIGNS {
        let at = a.terrain.as_ref().unwrap().signs[step];
        a.active_mut().unwrap().position = at.to_array();
        read_signs(&mut a, &mut game);
        assert!(a.active().unwrap().knows_sign(step));
    }
    let tune = a.terrain.as_ref().unwrap().tune();
    let known = a.active().unwrap().known_tune(a.terrain.as_ref().unwrap());
    assert_eq!(known, tune.map(Some));
    let tread = |a: &mut Adventure, game: &mut Game, save: &mut Campaign, symbol| {
        let at = a.terrain.as_ref().unwrap().plate(symbol);
        a.active_mut().unwrap().position = at.to_array();
        act(Command::Use(Target::Plate(symbol)), a, game, save);
    };
    // A wrong plate starts over.
    tread(&mut a, &mut game, &mut save, tune[0]);
    tread(&mut a, &mut game, &mut save, tune[2]);
    assert!(a.played.is_empty() && !a.active().unwrap().gate);
    let stars = save.available_stars();
    for _ in 0..2 {
        for symbol in tune {
            tread(&mut a, &mut game, &mut save, symbol);
        }
    }
    let island = a.active().unwrap();
    assert!(island.gate && island.amount(Good::Craft) >= 8);
    assert_eq!((save.feats.gates, save.available_stars()), (1, stars + 1));
}

#[test]
fn runaway_animals_turn_up_in_every_region_and_can_be_brought_home() {
    for region in Region::ALL {
        let level = Level::at(region as usize * CORE_HARBORS + 4);
        let found = (0..level.encounter_count()).any(|slot| {
            (0..12).any(|round| {
                level
                    .encounter_in(slot, round)
                    .is_some_and(|spec| spec.event == Event::Stray && !spec.title.is_empty())
            })
        });
        assert!(found, "{}", level.name);
    }
}

#[test]
fn an_animal_that_follows_leaves_the_arms_free() {
    let level = Level::at(5);
    let mut island = Island::new(level);
    let spec = level.encounter_in(0, 0).unwrap();
    assert_eq!(spec.event, Event::Stray);
    island.encounters.visits[0].status = EncounterStatus::Seeking;
    assert!(island.encounter_pickup(level, 0));
    assert_eq!(
        island.encounters.visits[0].status,
        EncounterStatus::Carrying
    );
    assert!(!island.has_cargo() && island.room_for(Good::Wood) > 0);
    // One errand at a time.
    assert!(!island.free_for(Event::Fire));
}

#[test]
fn books_from_before_the_sea_still_open() {
    let mut value = serde_json::to_value(Island::new(Level::at(4))).unwrap();
    let fields = value.as_object_mut().unwrap();
    for name in ["pearls", "signs", "gate"] {
        assert!(fields.remove(name).is_some());
    }
    let island: Island = serde_json::from_value(value).unwrap();
    assert_eq!((island.pearl_count(), island.gate), (0, false));
}
