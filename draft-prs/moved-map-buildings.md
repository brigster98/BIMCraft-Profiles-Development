<!-- claude-projects-attribution: {"github_login":"brigster98"} -->

_Draft: it works, and [the full tests](https://github.com/brigster98/BIMCraft-Profiles-Development/actions/runs/52675484533) are still running in our fork._

## In short

Buildings imported from OpenStreetMap often need to be moved or turned to fit the site. Two things went wrong after that.

- **The roof broke.** Turn, mirror or scale a building with a gambrel, dome or other folded roof, then use Update to Face. The folds stayed where they were and were cut to the new outline, so the roof came out misshapen. Now the folds go with the building.
- **The floor plans landed in the wrong place.** Rooms, doors and partitions were put where the map has the building, not where it stands. Now they are put inside the building, turned and mirrored with it.

## What it changes

- **Roofs** (`refold` in `commands.rs`). It only recognised a plain move. It now works out the move, turn, mirror image or scale that took the old outline to the new one, and takes the roof's points and folds along at the same heights. An outline whose shape was really changed is still cut, as before.
- **Mirror or turn?** A mirrored rectangle has the same corners as one turned half round, so the outline alone can't say which it was. When a mass is mirrored, `massing::mirrored` now lists its folded roof's outline the other way round there and then, which settles it. The roof stays where it is until Update to Face, and what is locked to one of its edges (a soffit's lines, a dormer cut) is numbered along, so it stays on the same edge.
- **Floor plans** (`osm_floor_plans`). `import_osm` now keeps where a building is mapped, in a text parameter `OSM Place`: three corners with their longitude and latitude. From that, `osm/place.rs` works out where the building stands now. What is fetched is asked for where the building is mapped, and put where it stands. Indoor Plans in the window uses the same code.
- **When it can't be told.** A building that was moved and also had its footprint changed, or whose parts were moved apart, is refused with the reason. It used to get rooms out in the open.

A building imported before this has no `OSM Place` and is treated as before. Importing it again adds it. Nothing changes in the file format.

## Not in here

The outer doors kept from the import (`OSM Entrances`) still don't move with a building that is moved before its shell is built. The docs already list that as not done yet.

## Tests

- `shell_tests`: five roof shapes, each turned by 90, 180 and 30 degrees, mirrored two ways and scaled; the roof is as high over the same place in the building as before. One more mirrors a building together with its roof, and one checks that a soffit on the roof's eave stays on that eave.
- `osm_plans_tests`: a school moved, turned, mirrored and scaled gets the same rooms and doors in the same places inside it, and the box that is fetched is the one where it is mapped. Another covers changed footprints, old imports, and a hand-edited `OSM Place`.

Both bugs were repeated by commands on #1274 and #1276 first.

With the related tests around them (masses, shells, imports), all pass locally on Linux.

The full CI on every Linux and Windows job is running in our fork: [the run](https://github.com/brigster98/BIMCraft-Profiles-Development/actions/runs/52675484533).

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01L6rqF8LgbXARRBuVEZXjGp
