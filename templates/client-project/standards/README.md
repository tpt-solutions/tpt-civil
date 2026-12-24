# Standards profile for this project

A standards profile holds the design values, their sources, owners and review dates for one
region or project. Reports read their values from a profile, and every report says which one it
used.

- Without a profile, the reports use the **generic placeholder profile** that ships with each
  app. Its values are placeholders, so a report made with it is not a design basis.
- To use your own profile, put it in this folder and run the reports with it:

      just profile=standards/my-region.toml report

- Start a profile for your region with the helper, which writes an owner line for each value and
  lists the values still to fill in:

      civil init-region --region NZ --currency NZD --tax-label "ex GST" --app retaining-wall --out standards/my-region.toml

- Check the profile and see what is due for review:

      just profile=standards/my-region.toml check
      just profile=standards/my-region.toml status

The process for filling in and reviewing values is in the tool repository:
docs/regions.md and docs/engineer-review.md.
